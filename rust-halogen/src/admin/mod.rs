pub mod dashboard;
pub mod resources;

use halogen::Panel;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<halogen_react::React>()
        // .brand_logo("/logo.svg")
        //     .dark_mode_brand_logo("/logo-dark.svg")
        //     .brand_logo_height("1.75rem")
        //     .favicon("/favicon.svg")
        .dashboard::<dashboard::AdminDashboard>()
}
