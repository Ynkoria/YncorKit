const KEYS: [Option<&str>; 2] = [
    option_env!("YNCORKIT_PLUGIN_KEY"),
    option_env!("YNCORKIT_SPARE_PLUGIN_KEY"),
];

pub fn keys() -> Vec<&'static str> {
    KEYS.into_iter().flatten().filter(|key| !key.is_empty()).collect()
}
