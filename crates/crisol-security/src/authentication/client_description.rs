use crate::DeviceType;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientDescription {
    pub ip_address: Option<String>,
    pub user_agent: String,
}

impl ClientDescription {
    pub(crate) const MOBILE_PLATFORMS: [&'static str; 3] = ["android", "iphone", "ipad"];
    pub(crate) const PLATFORMS: [(&'static str, &'static str); 7] = [
        ("Android", "android"),
        ("iPhone", "iphone"),
        ("iPad", "ipad"),
        ("Windows", "windows"),
        ("Mac OS X", "macos"),
        ("CrOS", "chromeos"),
        ("Linux", "linux"),
    ];
    // Order matters: Edge also says Chrome, and Chrome also says Safari.
    pub(crate) const BROWSERS: [(&'static str, &'static str); 6] = [
        ("Edg/", "edge"),
        ("OPR/", "opera"),
        ("Firefox/", "firefox"),
        ("Chrome/", "chrome"),
        ("Safari/", "safari"),
        ("curl/", "curl"),
    ];

    pub fn new(ip_address: Option<String>, user_agent: &str) -> Self {
        Self {
            ip_address,
            user_agent: user_agent.to_owned(),
        }
    }

    pub fn platform(&self) -> Option<&'static str> {
        Self::PLATFORMS
            .iter()
            .find(|(marker, _)| self.user_agent.contains(marker))
            .map(|(_, platform)| *platform)
    }

    pub fn browser(&self) -> Option<&'static str> {
        Self::BROWSERS
            .iter()
            .find(|(marker, _)| self.user_agent.contains(marker))
            .map(|(_, browser)| *browser)
    }

    pub fn device_type(&self) -> DeviceType {
        match self.platform() {
            Some(platform) if Self::MOBILE_PLATFORMS.contains(&platform) => DeviceType::Mobile,
            _ => DeviceType::Computer,
        }
    }
}
