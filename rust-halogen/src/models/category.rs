use laravel::auth::Access;
use laravel::str::Str;
use laravel::{
    auth::policy,
    model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model},
    time::Timestamp,
};

use crate::models::{Product, User, keeps_catalog};

#[model]
pub struct Category {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "parent_id")]
    pub parent: BelongsTo<Option<Category>>,
    #[has_many]
    pub products: HasMany<Product>,
}

pub struct CategoryPolicy;
#[policy]
impl CategoryPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }
    pub fn create(user: &User) -> Access {
        keeps_catalog(user)
    }
    pub fn update(user: &User, _category: &Category) -> Access {
        keeps_catalog(user)
    }
    pub fn delete(user: &User, _category: &Category) -> Access {
        keeps_catalog(user)
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        let name = fake.unique().word();
        create!(Category {
            slug: name.slug(),
            name,
        })
    }
}
