use crate::users::TableComponent;
use kaja_web::prelude::*;

#[component("user-row")]
pub struct User {
    #[attribute]
    index: Option<usize>,

    #[attribute]
    name: String,

    #[attribute]
    age: u64,

    #[attribute]
    active: bool,
}

impl Component for UserComponent {
    fn connected(&self) {
        let _ = self.render();
    }
}

impl UserComponent {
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
    let row: UserComponent = this_component(&button_element).ok().err()?;
    let table: TableComponent = this_component(&button_element).ok().err()?;
    let index: usize = row.get_attribute("index").err()?;
    table.toggle_user_active(index)
}
