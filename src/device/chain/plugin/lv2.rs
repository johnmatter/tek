use crate::prelude::*;
use super::*;

pub fn plug (uri: &str) -> Usually<PluginKind> {
    let world = ::livi::World::with_load_bundle(&uri);
    let features = world.build_features(::livi::FeaturesBuilder {
        min_block_length: 1,
        max_block_length: 65536,
    });
    let mut plugin = None;
    for p in world.iter_plugins() {
        plugin = Some(p);
        break
    }
    let plugin = plugin.unwrap();
    let mut port_list = vec![];
    for port in plugin.ports() {
        port_list.push(port);
    }
    Ok(PluginKind::LV2 {
        instance: unsafe {
            plugin.instantiate(features.clone(), 48000.0).expect("boop")
        },
        port_list,
        features,
        world,
    })
}
