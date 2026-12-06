use kaja_web::prelude::*;

#[component("some-thing")]
struct SomeThing {
    #[attribute]
    year: Option<i32>,
    title: String,
}

impl Component for SomeThingComponent {
    fn connected(&self) {
        self.render();
    }
}

impl SomeThingComponent {
    fn render(&self) {
        let content = html! {{
            <div>Message: <span class="message"></span></div>

            <button
                type="button"
                onclick="updateComponent(this)"
            >Update Message</button>
        }};

        let id = self.get_id();
        let Some(element) = get_element_by_id(id.as_str()) else {
            return;
        };

        element.set_inner_html(content.as_str());
    }

    fn say_hello(&self) {
        let data = self.borrow();
        let title = data.title.as_str();
        let message = format!("Hello {title}");
        log!(message.as_str());
        let _ = self.child_text(".message", message.as_str());
    }

    fn set_name(&self) {
        // internal state, not visible on the DOM use set_attribute for
        // things that should be on the DOM.
        let mut data = self.borrow_mut();
        data.title = "Programmer".to_string();
    }
}

#[callback("updateComponent")]
fn update_component(element: HtmlElement) {
    let component = get_parent_component::<SomeThingComponent>(&element);

    if component.is_err() {
        log!("No component.");
        return;
    }

    let component = component.unwrap();
    component.set_name();
    component.say_hello();
}

#[wasm_bindgen(start)]
pub fn init() {
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));
    console_error_panic_hook::set_once();
    init_callbacks();
}
