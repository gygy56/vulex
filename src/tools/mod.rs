pub mod analysis;
pub mod network;
pub mod osint;
pub mod project_management;
pub mod reconnaissance;
pub mod system;
pub mod vulnerability;
pub mod websec;

pub fn get_tools(category: usize) -> Vec<&'static str> {
    match category {
        0 => reconnaissance::get_tools(),
        1 => network::get_tools(),
        2 => websec::get_tools(),
        3 => vulnerability::get_tools(),
        4 => osint::get_tools(),
        5 => analysis::get_tools(),
        6 => system::get_tools(),
        7 => project_management::get_tools(),
        _ => vec![],
    }
}
