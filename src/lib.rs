mod canvas;
mod diff;
mod math;
pub use canvas::*;
pub use diff::Diff;
pub use math::*;

pub const ECO_MARKER: &str = "eco.enabled";

pub trait Theme {
    fn init(w: usize, h: usize) -> Self
    where
        Self: Sized;
    fn resize(&mut self, w: usize, h: usize);
    fn update(&mut self, dt: f32);
    fn render(&self, canvas: &mut Canvas);
}
pub struct Spec {
    pub id: &'static str,
    pub name: &'static str,
    pub palette: [Color; 5],
    pub init: fn(usize, usize) -> Box<dyn Theme>,
}
include!(concat!(env!("OUT_DIR"), "/catalog.rs"));
