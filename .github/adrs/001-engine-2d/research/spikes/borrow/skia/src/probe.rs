//! Shaders from a JSON file, [[name, text], ...], as Shadertoy has them, each inside a few lines that give them the names they expect.
use super::*;
use std::time::Instant;

/// What of GLSL can be given by names alone. SkSL has vec2, mat2 and out already.
const HEAD: &str = "uniform shader iChannel0; uniform float3 iResolution; uniform float iTime; uniform float4 iMouse;
vec4 texture(vec2 uv) { return iChannel0.eval(vec2(uv.x, 1 - uv.y) * iResolution.xy); }
";
const TAIL: &str = "\nhalf4 main(float2 p) { vec4 o; mainImage(o, vec2(p.x, iResolution.y - p.y)); return half4(o); }";

fn wrap(code: &str) -> String {
    let code = code.replace("textureLod(iChannel0,", "texture(iChannel0,").replace("texture(iChannel0,", "texture(");
    // The third number of textureLod has nowhere to go: a child has no smaller copies of itself.
    let mut out = String::new();
    let mut rest = code.as_str();
    while let Some(i) = rest.find("texture(") {
        let (from, mut open, mut cut) = (i + 8, 1, None);
        let end = rest[from..].char_indices().find(|(j, c)| { match c { '(' => open += 1, ')' => open -= 1, ',' if open == 1 => cut = Some(from + j), _ => {} } open == 0 }).unwrap().0 + from;
        out += &rest[..cut.unwrap_or(end)];
        rest = &rest[end..];
    }
    HEAD.to_string() + &out + rest + TAIL
}

pub fn main() {
    let ms = |t: Instant| t.elapsed().as_secs_f32() * 1e3;
    let list: Vec<(String, String)> = serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(std::env::args().nth(2).unwrap()).unwrap()).unwrap()
        .as_array().unwrap().iter().map(|v| (v[0].as_str().unwrap().into(), v[1].as_str().unwrap().into())).collect();
    let size = (512, 512);
    let mut surface = surfaces::raster_n32_premul(size).unwrap();
    surface.canvas().clear(Color::RED);
    surface.canvas().draw_rect(Rect::from_xywh(0.0, 480.0, 512.0, 32.0), &paint(Color::BLUE)); // the lowest lines are blue
    let under = surface.image_snapshot();
    let mut out = vec![0u8; 512 * 512 * 4];
    let mut card = metal::Card::new(size, metal_map(&mut out), 0);
    for (name, code) in &list {
        let begun = Instant::now();
        let mut made = RuntimeEffect::make_for_shader(wrap(code), None);
        let took = ms(begun);
        // Values of the author's own, which play hands over by name, are numbers that nobody has declared.
        let mut own = String::new();
        while let Some(name) = made.as_ref().err().and_then(|e| Some(e.split_once("unknown identifier '")?.1.split('\'').next()?.to_string())).filter(|n| !own.contains(&format!(" {n};"))) {
            own += &format!("uniform float {name}; ");
            made = RuntimeEffect::make_for_shader(own.clone() + &wrap(code), None);
        }
        match made {
            Err(e) => println!("NO   {name}: {}", e.lines().take(2).collect::<Vec<_>>().join(" / ")),
            Ok(e) => {
                let mut numbers = vec![0.5f32; e.uniform_size() / 4];
                for (name, v) in [("iResolution", &[512.0f32, 512.0, 1.0][..]), ("iTime", &[1.0]), ("iMouse", &[10.0, 44.0, 0.0, 0.0])] {
                    if let Some(u) = e.find_uniform(name) { numbers[u.offset() / 4..][..v.len()].copy_from_slice(v) }
                }
                let numbers: Vec<u8> = numbers.iter().flat_map(|v| v.to_ne_bytes()).collect();
                let below = under.to_shader(None, FilterMode::Linear, None).unwrap();
                let mut p = Paint::default();
                p.set_shader(e.make_shader(Data::new_copy(&numbers), &[below.into()], None));
                let one = |s: &mut Surface| { s.canvas().clear(Color::BLACK); s.canvas().draw_paint(&p); };
                let begun = Instant::now();
                one(&mut surface);
                let cpu = ms(begun);
                let px = surface.peek_pixels().unwrap().get_color((250, 250));
                let begun = Instant::now();
                one(&mut card.surface);
                card.finish(&mut []);
                let first = ms(begun);
                let begun = Instant::now();
                one(&mut card.surface);
                card.finish(&mut []);
                println!("yes  {name}: compiled in {took:.2} ms, 512 by 512: processor {cpu:.1} ms, card {first:.1} ms the first time, {:.1} after; middle {:?}", ms(begun), (px.r(), px.g(), px.b()));
            }
        }
    }
    println!("\nerrors:");
    for bad in ["half4 main(float2 p) {\n  float r = lenght(p);\n  return half4(r);\n}", "half4 main(float2 p) {\n  float r = p;\n  return half4(r)\n}", "half4 main(float2 p) {\n  float half = 1.0; int i = 0; while (i < 3) { i++; }\n  return half4(half);\n}"] {
        println!("{}\n", RuntimeEffect::make_for_shader(bad, None).err().unwrap_or("compiles".into()));
    }
    svg();
}

fn metal_map(_: &mut [u8]) -> &'static mut [u8] {
    // Memory at a page, which the card needs.
    let v = vec![0u8; 512 * 512 * 4 + 32768].leak();
    let skip = v.as_ptr().align_offset(16384);
    &mut v[skip..][..512 * 512 * 4]
}

fn svg() {
    let text = std::fs::read(std::env::args().nth(3).unwrap()).unwrap();
    let begun = Instant::now();
    let mut dom = svg::Dom::from_bytes(&text, FontMgr::new()).unwrap();
    let read = begun.elapsed().as_secs_f32() * 1e3;
    dom.set_container_size((1200, 800));
    let info = ImageInfo::new((1200, 800), ColorType::RGBA8888, AlphaType::Premul, None);
    let mut s = surfaces::raster(&info, None, None).unwrap();
    s.canvas().clear(hex(0x0d0718, 1.0));
    let begun = Instant::now();
    dom.render(s.canvas());
    println!("svg: read in {read:.2} ms, drawn in {:.2} ms", begun.elapsed().as_secs_f32() * 1e3);
    let mut px = vec![0u8; 1200 * 800 * 4];
    s.read_pixels(&info, &mut px, 1200 * 4, (0, 0));
    std::fs::write(std::env::args().nth(4).unwrap(), px).unwrap();
}
