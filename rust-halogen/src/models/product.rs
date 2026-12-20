use laravel::{
    auth::{Access, policy},
    db::Json,
    model::{BelongsTo, Faker, IntoCreate, create, factory, model},
    numeric::Decimal,
    time::Timestamp,
};

use laravel::str::Str;

use serde::{Deserialize, Serialize};

use crate::models::{Category, User};

/// Whether the store sells a product. Its label, color and icon are the same in the
/// form's buttons and the list's badges.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasColor,
    halogen::HasIcon,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum ProductStatus {
    /// Still being written up; the store doesn't show it.
    #[color(Gray)]
    #[icon(Pencil)]
    Draft,
    #[color(Success)]
    #[icon(CircleCheck)]
    Active,
    /// Kept for order history and hidden from the storefront.
    #[color(Warning)]
    #[icon(Archive)]
    Archived,
}

/// Something the shop sells, found by its slug in URLs, as in
/// `/admin/products/aria-headphones/edit`.
#[model(route_key = "slug")]
pub struct Product {
    pub id: i64,
    pub category_id: i64,
    pub name: String,
    pub slug: String,
    /// The stock-keeping unit that the warehouse labels the product with.
    pub sku: String,
    pub description: Option<String>,
    pub price: Decimal,
    /// The units on the shelf.
    #[default]
    pub stock: i32,
    pub status: ProductStatus,
    #[default]
    pub featured: bool,
    /// The paths of the product's photos on the `public` disk, the first of them its
    /// cover.
    pub images: Option<Json<Vec<String>>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub category: BelongsTo<Category>,
}

/// Every member of the team keeps the catalog, until the next chapter narrows it.

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }
    pub fn create(user: &User) -> Access {
        keeps_catalog(user)
    }
    pub fn update(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }
    pub fn delete(user: &User, _product: &Product) -> Access {
        keeps_catalog(user)
    }
}

pub fn keeps_catalog(user: &User) -> Access {
    if user.is_admin() {
        Access::allow()
    } else {
        Access::deny("Only an Admin can changes the catalog.")
    }
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        let name = fake.words(3);
        create!(Product {
            category: Category::factory(),
            slug: name.slug(),
            sku: format!("SKU-{}", fake.unique().alphanumeric(8).to_uppercase()),
            name,
            price: fake.decimal(5..=500, 2),
            stock: fake.number(0..1000),
            status: ProductStatus::Active,
        })
    }
}
