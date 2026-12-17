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

    ignored_field: bool,
}

impl Component for UserRowComponent {
    fn connected(&self) {
        if let Err(e) = self.render() {
            error!(e.to_string());
        }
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
