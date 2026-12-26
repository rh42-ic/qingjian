//! IBus 前端的界面文案：`locales/` 下每种语言一份，跟随系统语言。

bamboo_slip_i18n::catalog! {
    pub static CATALOG = {
        "zh-Hans" => "../locales/zh-Hans.toml",
        "zh-Hant" => "../locales/zh-Hant.toml",
        "en" => "../locales/en.toml",
    };
}

pub fn tr(key: &'static str) -> &'static str {
    CATALOG.get(key)
}

#[cfg(test)]
mod tests {
    use super::CATALOG;

    #[test]
    fn catalogs_are_consistent() {
        let problems = CATALOG.problems();
        assert!(problems.is_empty(), "{problems:#?}");
    }
}
