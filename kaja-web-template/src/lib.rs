use kaja_web::prelude::*;

#[component("hello-card")]
struct HelloCard {
    #[attribute]
    name: String,
}

impl Component for HelloCardComponent {
    fn connected(&self) {
        let name = self.get_attribute_string();

        let content = html! {{
            <strong>Hello $name (from Rust)!</strong>
        }};

        if let Some(element) = get_element_by_id(&self.get_id()) {
            element.set_inner_html(content.as_str());
        }
    }

    fn disconnected(&self) {}

    fn attribute_changed(&self, _name: &str, _old_value: &str, _new_value: &str) {}
}

#[wasm_bindgen(start)]
pub fn main() {
    init_callbacks();
    log!("WASM Component Created");
}
