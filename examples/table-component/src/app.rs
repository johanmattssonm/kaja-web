use kaja_web::prelude::*;

#[component("app-component")]
pub struct App {}

impl Component for AppComponent {
    fn connected(&self) {
        self.render();
    }
}

impl AppComponent {
    fn render(&self) {
        let id = self.get_id();

        let html = html! {{
            <h1 id="heading">List of Users</h1>
            <user-table id="users-table"></user-table>
        }};

        if let Some(component_tag) = get_element_by_id(&id) {
            component_tag.set_inner_html(&html);
        }
    }
}
