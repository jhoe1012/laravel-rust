pub mod dashboard;
pub mod resources;

use halogen::{Icon, NavigationGroup, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<halogen_react::React>()
        // .brand_logo("/logo.svg")
        //     .dark_mode_brand_logo("/logo-dark.svg")
        //     .brand_logo_height("1.75rem")
        //     .favicon("/favicon.svg")
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog).icon(Icon::Store),
        ])
        .dashboard::<dashboard::AdminDashboard>()
        .resource::<resources::ProductResource>()
        .resource::<resources::CustormerResource>()
        .resource::<resources::CategoryResource>()
}
