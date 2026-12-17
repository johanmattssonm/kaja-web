use kaja_web::prelude::*;

#[component("app-component")]
pub struct App {
    #[attribute("selected-name")]
    selected: String,
}

impl Component for AppComponent {
    fn connected(&self) {
        self.render();
    }
}

impl AppComponent {
    fn render(&self) {
        let id = self.get_id();
        let selected = self.get_attribute_string("selected-name");

        let html = html! {{
            <h1 id="heading">List of Users</h1>
            <p>Activated User: $(selected.clone().unwrap_or_default())</p>
            <users-collection id="users-table"></users-collection>
        }};

        if let Some(component_tag) = get_element_by_id(&id) {
            component_tag.set_inner_html(&html);
        }
    }
}
