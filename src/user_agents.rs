#[allow(dead_code)]
pub struct UserAgents {
    pub chrome: &'static [&'static str],
    pub firefox: &'static [&'static str],
    pub safari: &'static [&'static str],
    pub opera: &'static [&'static str],
    pub internet_explorer: &'static [&'static str],
}

pub static USER_AGENTS: UserAgents = UserAgents {
    chrome: &["Chrome user agent"],
    firefox: &["Firefox user agent"],
    safari: &["Safari user agent"],
    opera: &["Opera user agent"],
    internet_explorer: &["Internet Explorer user agent"],
};
