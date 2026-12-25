//! Way A: a scene file with data beside it. This turns the two into the same tree that a program would print.
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub struct SceneFile {
    file: PathBuf,
    seen: Vec<Option<SystemTime>>,
    /// What to do on an event, by event and id.
    on: Vec<(String, String, Value)>,
    data: Option<PathBuf>,
}

type Env = Map<String, Value>;

fn find<'a>(env: &'a Env, path: &str) -> Result<&'a Value, String> {
    let mut at: Option<&Value> = None;
    for (n, k) in path.split('.').enumerate() {
        let next = match at {
            None => env.get(k),
            Some(Value::Array(a)) => k.parse::<usize>().ok().and_then(|i| a.get(i)),
            Some(v) => v.get(k),
        };
        let has = || match at { None => env.keys().cloned().collect::<Vec<_>>().join(" "), Some(Value::Object(o)) => o.keys().cloned().collect::<Vec<_>>().join(" "), Some(Value::Array(a)) => format!("a list of {}", a.len()), _ => "nothing in it".into() };
        at = Some(next.ok_or_else(|| format!("{{{path}}}: there is no \"{k}\"{}. There is: {}", if n > 0 { " in it" } else { "" }, has()))?);
    }
    at.ok_or("{} is empty".into())
}

fn text(v: &Value) -> String {
    v.as_str().map_or_else(|| v.to_string(), String::from)
}

/// A text that is only {a.b} becomes that value, of whatever type. In a longer text each {a.b} becomes text.
fn put(s: &str, env: &Env) -> Result<Value, String> {
    if let Some(p) = s.strip_prefix('{').and_then(|s| s.strip_suffix('}')).filter(|p| !p.contains(['{', '}'])) {
        return find(env, p.trim()).cloned();
    }
    let (mut out, mut rest) = (String::new(), s);
    while let Some((a, b)) = rest.split_once('{') {
        let (p, b) = b.split_once('}').ok_or(format!("\"{s}\" has a {{ with no }}"))?;
        out += a;
        out += &text(find(env, p.trim())?);
        rest = b;
    }
    Ok(Value::String(out + rest))
}

fn holds(cond: &str, env: &Env) -> Result<bool, String> {
    let side = |s: &str| -> Result<Value, String> {
        let s = s.trim();
        match s.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
            Some(t) => Ok(t.into()),
            None => serde_json::from_str(s).ok().filter(|v: &Value| !v.is_string()).map_or_else(|| find(env, s).cloned(), Ok),
        }
    };
    for (op, want) in [("==", true), ("!=", false)] {
        if let Some((a, b)) = cond.split_once(op) {
            return Ok((side(a)? == side(b)?) == want);
        }
    }
    Ok(!matches!(side(cond)?, Value::Null | Value::Bool(false)))
}

struct Grow<'a> {
    widgets: &'a Env,
    on: Vec<(String, String, Value)>,
}

impl Grow<'_> {
    fn part(&mut self, v: &Value, env: &Env, scope: &str, deep: usize) -> Result<Vec<Value>, String> {
        let Value::Object(o) = v else { return Err(format!("a part is an object, and this is {v}")) };
        if deep > 60 {
            return Err("a widget uses itself without an end".into());
        }
        let word = |k: &str| o.get(k).and_then(Value::as_str);
        if let Some(list) = word("each") {
            let name = word("as").ok_or("\"each\" needs \"as\", the name for one of the list")?;
            let show = o.get("show").ok_or("\"each\" needs \"show\", the part to repeat")?;
            let all = find(env, list)?.as_array().cloned().ok_or(format!("\"each\": {list} is no list"))?;
            let mut out = vec![];
            for (n, one) in all.into_iter().enumerate() {
                let mut env = env.clone();
                env.insert(name.into(), one);
                env.insert(format!("{name}_n"), json!(n));
                if word("if").map_or(Ok(true), |c| holds(c, &env))? {
                    out.extend(self.part(show, &env, scope, deep + 1)?);
                }
            }
            return Ok(out);
        }
        if !word("if").map_or(Ok(true), |c| holds(c, env))? {
            return Ok(vec![]);
        }
        if let Some(name) = word("use") {
            let w = self.widgets.get(name).ok_or(format!("there is no widget \"{name}\". There are: {}", self.widgets.keys().cloned().collect::<Vec<_>>().join(" ")))?;
            let mut inner = env.clone();
            for (k, v) in o.get("with").and_then(Value::as_object).into_iter().flatten() {
                inner.insert(k.clone(), if let Value::String(s) = v { put(s, env)? } else { v.clone() });
            }
            return self.part(w, &inner, scope, deep + 1).map_err(|e| format!("in the widget \"{name}\": {e}"));
        }
        let mut out = Map::new();
        for (k, v) in o.iter().filter(|(k, _)| !["children", "if", "on"].contains(&k.as_str())) {
            out.insert(k.clone(), if let Value::String(s) = v { put(s, env)? } else { v.clone() });
        }
        let own = |s: &str| if scope.is_empty() { s.to_string() } else { format!("{scope}/{s}") };
        if let Some(Value::Object(on)) = o.get("on") {
            let id = out.get("id").and_then(Value::as_str).ok_or("a part with \"on\" needs an \"id\"")?;
            for (event, act) in on {
                self.on.push((event.clone(), own(id), fill(act, env)?));
            }
        }
        let inner = out.get("scope").and_then(Value::as_str).map_or(scope.to_string(), own);
        if let Some(kids) = o.get("children") {
            let mut all = vec![];
            for k in kids.as_array().ok_or("\"children\" must be a list")? {
                all.extend(self.part(k, env, &inner, deep + 1)?);
            }
            out.insert("children".into(), Value::Array(all));
        }
        Ok(vec![Value::Object(out)])
    }
}

/// In an action {id}, {on} and {index} are left for the moment of the event.
fn fill(v: &Value, env: &Env) -> Result<Value, String> {
    let mut env = env.clone();
    for k in ["id", "on", "index", "key"] {
        env.insert(k.into(), format!("{{{k}}}").into());
    }
    deep(v, &env)
}

fn deep(v: &Value, env: &Env) -> Result<Value, String> {
    Ok(match v {
        Value::String(s) => put(s, env)?,
        Value::Array(a) => Value::Array(a.iter().map(|v| deep(v, env)).collect::<Result<_, _>>()?),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| Ok((k.clone(), deep(v, env)?))).collect::<Result<_, String>>()?),
        v => v.clone(),
    })
}

fn read(p: &Path) -> Result<Value, String> {
    let name = p.file_name().unwrap_or_default().to_string_lossy();
    let s = std::fs::read_to_string(p).map_err(|e| format!("{name}: {e}"))?;
    serde_json::from_str(&s).map_err(|e| format!("{name} is not JSON: {e}"))
}

impl SceneFile {
    pub fn new(file: &str) -> SceneFile {
        SceneFile { file: file.into(), seen: vec![], on: vec![], data: None }
    }

    /// The scene, if a file has changed since the last time.
    pub fn look(&mut self) -> Option<Result<Value, String>> {
        let time = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
        let now: Vec<_> = [Some(&self.file), self.data.as_ref()].into_iter().flatten().map(|p| time(p)).collect();
        if !self.seen.is_empty() && now == self.seen {
            return None;
        }
        let scene = self.read();
        self.seen = [Some(&self.file), self.data.as_ref()].into_iter().flatten().map(|p| time(p)).collect();
        Some(scene)
    }

    fn read(&mut self) -> Result<Value, String> {
        let all = read(&self.file)?;
        let none = Map::new();
        if let Some(k) = all.as_object().and_then(|o| o.keys().find(|k| !["data", "widgets", "show"].contains(&k.as_str()))) {
            return Err(format!("a scene file has data, widgets and show, and not \"{k}\""));
        }
        let env = match &all["data"] {
            Value::String(f) => {
                let f = self.file.parent().unwrap_or(Path::new(".")).join(f);
                self.data = Some(f.clone());
                read(&f)?.as_object().cloned().ok_or("the data file must be an object")?
            }
            Value::Object(o) => o.clone(),
            Value::Null => Map::new(),
            _ => return Err("\"data\" is an object, or the name of a file with one".into()),
        };
        let mut g = Grow { widgets: all["widgets"].as_object().unwrap_or(&none), on: vec![] };
        let show = all.get("show").ok_or("a scene file needs \"show\", the part to show")?;
        let scene = g.part(show, &env, "", 0)?.into_iter().next().ok_or("\"show\" shows nothing")?;
        self.on = g.on;
        Ok(scene)
    }

    /// {"set": "a.b", "to": value} changes the data file, {"run": [...]} starts a command.
    pub fn event(&mut self, e: &Value) -> Result<(), String> {
        let (kind, id) = (e["event"].as_str().unwrap_or(""), e["id"].as_str().unwrap_or(""));
        let mut env = e.as_object().cloned().unwrap_or_default();
        env.retain(|_, v| !v.is_null());
        for (_, _, act) in self.on.iter().filter(|o| o.0 == kind && o.1 == id) {
            // Dropped on nothing: an action that asks where has nothing to do.
            if act.to_string().contains("{on}") && !env.contains_key("on") {
                continue;
            }
            let act = deep(act, &env)?;
            if let Some(path) = act["set"].as_str() {
                let f = self.data.clone().ok_or("\"set\" needs \"data\" to be the name of a file")?;
                let mut data = read(&f)?;
                let at = data.pointer_mut(&format!("/{}", path.replace('.', "/"))).ok_or(format!("\"set\": there is no {path} in the data"))?;
                *at = act["to"].clone();
                std::fs::write(&f, serde_json::to_string_pretty(&data).unwrap()).map_err(|e| e.to_string())?;
            } else if let Some(run) = act["run"].as_array() {
                let words: Vec<String> = run.iter().map(text).collect();
                let out = std::process::Command::new(words.first().ok_or("\"run\" is empty")?).args(&words[1..]).current_dir(self.file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."))).output().map_err(|e| format!("\"run\" {words:?}: {e}"))?;
                if !out.status.success() {
                    return Err(format!("\"run\" {words:?} failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
                }
            } else {
                return Err(format!("an action has \"set\" and \"to\", or \"run\", and this is {act}"));
            }
        }
        Ok(())
    }
}
