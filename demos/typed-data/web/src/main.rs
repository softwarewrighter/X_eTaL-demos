fn main() {
    console_error_panic_hook::set_once();
    yew::Renderer::<typed_data_web::app::App>::new().render();
}
