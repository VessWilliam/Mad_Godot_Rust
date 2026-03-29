use godot::prelude::*;

#[derive(GodotClass)]
#[class(base = Node, init)]
pub struct MainLayer {
    #[base]
    base: Base<Node>,
}

#[godot_api]
impl MainLayer {
    #[func]
    pub fn say_hello(&self) {
        godot_print!("Hello world !");
    }
}
