use crate::prelude::*;
use super::*;

pub fn plug_in (path: &str) -> Usually<PluginKind> {
    let world = ::livi::World::with_load_bundle(&path);
    world.build_features(::livi::FeaturesBuilder {
        min_block_length: 1,
        max_block_length: 65536,
    });
    let mut plugin = None;
    for p in world.iter_plugins() {
        plugin = Some(p);
        break
    }
    let result = PluginKind::LV2(plugin.unwrap());
    Ok(result)
}
