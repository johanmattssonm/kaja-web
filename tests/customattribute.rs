use kaja_web::prelude::*;
use wasm_bindgen_test::*;

#[path = "common.rs"]
mod common;

#[component("test-code")]
pub struct TestCode {
    #[attribute("line-numbers")]
    pub line_numbers: bool,
    pub code: String,
}

impl Component for TestCodeComponent {
    fn connected(&self) {}

    fn disconnected(&self) {}

    fn attribute_changed(&self, _name: &str, _old_value: &str, _new_value: &str) {}
}

#[wasm_bindgen_test]
fn test_attributes_in_component() {
    common::setup_test();

    let content = html! {{
        <test-code
            id="test-block"
            line-numbers="true"
        </test-code>
    }};

    try_inner_html("#test-div", &content).unwrap();

    let component = TestCodeComponent::get_component("test-block")
        .expect("Component not found in global store");

    let attr = component.get_attribute_string("line-numbers").unwrap();
    assert_eq!(attr, "true");

    let attr: bool = component.get_attribute("line-numbers").unwrap();
    assert_eq!(attr, true);

    let attr_not_kebab = component.get_attribute_string("line_numbers");
    assert!(attr_not_kebab.is_none());
}
