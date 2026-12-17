use crate::users::TableComponent;
use kaja_web::prelude::*;

#[component("user-row")]
pub struct UserRow {
    #[attribute]
    index: Option<usize>,

    #[attribute]
    name: String,

    #[attribute]
    age: u64,

    #[attribute]
    active: bool,
}

impl Component for UserRowComponent {
    fn connected(&self) {
        let _ = self.render();
    }

    fn attribute_changed(&self, _name: &str, _old_value: &str, _new_value: &str) {
        let _ = self.render();
    }
}

impl UserRowComponent {
    fn render(&self) -> Result<()> {
        let data = self.borrow();

        let active_button_label = if data.active {
            "Deactivate"
        } else {
            "Activate"
        };

        let active_label = if data.active { "active" } else { "deactive" };

        let html = html! {{
            <h1>$(data.name)</h1>
            <p>$(data.age)</p>
            <p>$active_label</p>
            <p><button onclick="toggleActivate(this)">$active_button_label</button></p>
        }};

        let component_tag = self.get_tag()?;
        component_tag.set_inner_html(html.as_str());

        Ok(())
    }
}

#[callback("toggleActivate")]
fn toggle_activate(button_element: HtmlElement) -> Result<()> {
    let row: UserRowComponent = this_component(&button_element)?;
    let table: TableComponent = this_component(&button_element)?;
    let index: usize = row.get_attribute("index").err()?;
    table.toggle_user_active(index)
}
