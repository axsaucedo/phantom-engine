//! Stands in until the effects spike has the real one, with the same shape.
#![allow(dead_code)]
pub struct Gpu;
pub struct Pass<'a> {
    pub code: &'a str,
    pub rect: (f32, f32, f32, f32),
    pub time: f32,
    pub mouse: (f32, f32),
    pub values: &'a [(String, f32)],
}
impl Gpu {
    pub fn new(_: u32, _: u32) -> Result<Gpu, String> {
        Err("no shaders yet".into())
    }
    pub fn check(&mut self, _: &str, _: &[String]) -> Result<(), String> {
        Ok(())
    }
    pub fn run(&mut self, _: &[u8], _: &[Pass], _: &mut [u8]) -> Result<(), String> {
        Ok(())
    }
}
