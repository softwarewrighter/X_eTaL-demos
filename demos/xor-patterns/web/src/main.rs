fn main() {
    console_error_panic_hook::set_once();
    yew::Renderer::<xor_patterns_web::app::App>::new().render();
}
