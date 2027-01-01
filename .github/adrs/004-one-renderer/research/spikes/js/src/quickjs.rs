//! QuickJS-ng, by the crate rquickjs, which builds it from its source in C.
use crate::{LARGE, LONG, LOST, native};
use rquickjs::context::EvalOptions;
use rquickjs::{CatchResultExt, Context, Ctx, Function, Runtime, TypedArray, Value};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

pub const NAME: &str = "QuickJS-ng";

pub struct Js { c: Context, r: Runtime, began: Rc<Cell<Instant>>, stopped: Rc<Cell<bool>> }

fn text<'js>(c: &Ctx<'js>, v: Value<'js>) -> String {
    c.globals().get::<_, Function>("String").and_then(|f| f.call((v,))).unwrap_or_default()
}
fn eval(c: &Ctx, code: &str, name: &str) -> Result<String, String> {
    let mut o = EvalOptions::default();
    (o.strict, o.filename) = (false, Some(name.into()));
    match c.eval_with_options::<Value, _>(code, o).catch(c) { Ok(v) => Ok(text(c, v)), Err(e) => Err(e.to_string()) }
}

impl Js {
    pub fn new() -> Js {
        let (r, began, stopped) = (Runtime::new().unwrap(), Rc::new(Cell::new(Instant::now())), Rc::new(Cell::new(false)));
        let (b, s) = (began.clone(), stopped.clone());
        r.set_interrupt_handler(Some(Box::new(move || { let long = b.get().elapsed() > LONG; if long { s.set(true) } long })));
        r.set_memory_limit(LARGE);
        r.set_max_stack_size(1 << 20);
        r.set_host_promise_rejection_tracker(Some(Box::new(|c, _, why, handled| { let t = (!handled).then(|| text(&c, why)); LOST.with(|l| *l.borrow_mut() = t) })));
        let c = Context::full(&r).unwrap();
        c.with(|c| {
            let f = Function::new(c.clone(), |c: Ctx, name: String, a: String| native(&name, &a, &mut |code, name| eval(&c, code, name))).unwrap();
            c.globals().set("__native", f).unwrap()
        });
        Js { c, r, began, stopped }
    }
    pub fn run(&self, code: &str, name: &str) -> Result<String, String> {
        self.began.set(Instant::now());
        let got = self.c.with(|c| eval(&c, code, name));
        while self.r.is_job_pending() { let _ = self.r.execute_pending_job(); }
        if self.stopped.get() { Err("2 seconds".into()) } else { got }
    }
    pub fn numbers(&self, name: &str, n: usize) -> Vec<f64> {
        self.c.with(|c| { let a: TypedArray<f64> = c.globals().get(name).unwrap(); let b: &[f64] = a.as_ref(); b[..n].to_vec() })
    }
    pub fn tidy(&self) { self.r.run_gc() }
}
