mod adapter;
mod connectivity;
mod name_lookup;
mod ping;
mod proxy;
mod wifi;

pub use adapter::{Adapter, AdapterKind, Traffic};
pub use connectivity::{Connectivity, connectivity};
pub use name_lookup::{clear_name_cache, lookup_time};
pub use ping::ping;
pub use proxy::ProxySettings;
pub use wifi::{Wifi, wifi};
