use halogen::{
    Icon,
    form::{Derive, Form, Select, TextInput},
    table::{Table, TextColumn},
};

use crate::{
    admin::Department,
    models::{Category, CategoryPolicy},
};

#[halogen::resource(
    model= Category,
    policy=CategoryPolicy,
simple,
navigation_icon = Icon::FolderTree,
navigation_group = Department::Catalog,
navigation_sort = 2,
record_title_attribute = Category::name
)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((
            TextInput::new(Category::name).required().max_length(255),
            TextInput::new(Category::slug)
                .derive_from(Category::name, Derive::Slug)
                .required()
                .max_length(255)
                .unique(),
            Select::tree(Category::parent_id, Category::name, Category::parent_id)
                .label("Parent")
                .ignore_record(),
        ))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            TextColumn::relationship(Category::parent, Category::name)
                .label("Parent")
                .placeholder("Top Level"),
            TextColumn::count(Category::products).label("Products").sortable(),
        ))
    }
}
