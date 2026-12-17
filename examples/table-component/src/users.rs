use kaja_web::prelude::*;

#[derive(Clone)]
pub struct User {
    name: String,
    email: String,
    active: bool,
}

#[component("user-table")]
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
                email: "hello@example.com".into(),
                active: true,
            },
            User {
                name: "Bob".into(),
                email: "info@example.com".into(),
                active: false,
            },
            User {
                name: "Cecilia".into(),
                email: "admin@example.com".into(),
                active: true,
            },
            User {
                name: "Daniel".into(),
                email: "user@example.com".into(),
                active: false,
            },
        ]
    }

    fn load_rows(&self) {
        let mut data = self.borrow_mut();
        data.users = Self::load_table_data();
    }

    fn render(&self) -> Result<()> {
        let mut rows = html! {{
            <div class="table-row">
                <div>
                    Name
                </div>

                <div>
                    Email
                </div>

                <div>
                    Active
                </div>

                <div>
                </div>

                <div>
                </div>
            </div>
        }};

        let data = self.borrow();
        for (index, user) in data.users.iter().enumerate() {
            let row = html! {{
                <user-row
                    index="$index"
                    name="$(user.name)"
                    email="$(user.email)"
                    active="$(user.active)"
                ></user-row>
            }};

            rows.push_str(row.as_str());
        }

        let component_tag = self.get_tag()?;
        component_tag.set_inner_html(rows.as_str());

        Ok(())
    }

    pub fn toggle_user_active(&self, index: usize) -> Result<()> {
        {
            let mut state = self.borrow_mut();
            let row = state.users.get_mut(index).err()?;
            row.active = !row.active;
        }

        self.render()
    }

    pub fn delete_user(&mut self, index: usize) -> Result<()> {
        {
            let mut state = self.borrow_mut();
            state.users.remove(index);
        }

        self.render()
    }
}
