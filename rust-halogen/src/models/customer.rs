use laravel::{
    auth::{Access, policy},
    model::{Faker, IntoCreate, create, factory, model},
    time::Timestamp,
};

use crate::models::User;

#[model]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub country: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct CustomerPolicy;

#[policy]
impl CustomerPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }
    pub fn create(_user: &User) -> bool {
        true
    }
    pub fn update(_user: &User, _customer: &Customer) -> bool {
        true
    }
    pub fn delete(user: &User, _customer: &Customer) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin deletes a customer.")
        }
    }
}

#[factory(Customer)]
pub struct CustomerFactory;

impl CustomerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
        create!(Customer {
            name: fake.name(),
            email: fake.unique().email(),
            country: "US"
        })
    }
}
