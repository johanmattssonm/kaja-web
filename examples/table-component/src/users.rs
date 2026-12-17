use crate::userrow::UserRowComponent;
use kaja_web::prelude::*;

#[derive(Clone)]
struct User {
    name: String,
    age: u64,
    active: bool,
}

#[component("users-collection")]
pub struct Table {
    users: Vec<User>,
    row_generation: u64,
}

impl Component for TableComponent {
    fn connected(&self) {
        self.load_rows();
        if let Err(e) = self.render() {
            error!(e.to_string());
        }
    }
}

impl TableComponent {
    fn load_table_data() -> Vec<User> {
        vec![
            User {
                name: "Alice".into(),
                age: 31,
                active: true,
            },
            User {
                name: "Bob".into(),
                age: 42,
                active: false,
            },
            User {
                name: "Cecilia".into(),
                age: 27,
                active: true,
            },
            User {
                name: "Daniel".into(),
                age: 55,
                active: false,
            },
        ]
    }

    fn load_rows(&self) {
        let mut data = self.borrow_mut();
        data.users = Self::load_table_data();
    }

    fn render(&self) -> Result<()> {
        let mut rows = String::new();

        {
            let data = self.borrow();
            for (index, user) in data.users.iter().enumerate() {
                let row = html! {{
                    <user-row
                        index="$index"
                        name="$(user.name)"
                        age="$(user.age)"
                        active="$(user.active)"
                    ></user-row>
                }};

                rows.push_str(row.as_str());
            }
        }

        let component_tag = self.get_tag()?;
        component_tag.set_inner_html(rows.as_str());

        Ok(())
    }

    fn toggle_user_active(&self, index: usize) -> Result<()> {
        {
            let mut state = self.borrow_mut();
            let row = state.users.get_mut(index).err()?;
            row.active = !row.active;
        }

        self.render()
    }
}

#[callback("toggleActivate")]
fn toggle_activate(button_element: HtmlElement) -> Result<()> {
    let row: UserRowComponent = this_component(&button_element).ok().err()?;
    let table: TableComponent = this_component(&button_element).ok().err()?;
    let index: usize = row.get_attribute("index").err()?;
    table.toggle_user_active(index)
}
