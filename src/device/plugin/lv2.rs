use crate::prelude::*;
use super::*;

pub fn plug_in (uri: &str) -> Usually<PluginKind> {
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
    let mut portList = vec![];
    for port in plugin.ports() {
        portList.push(port);
    }
    Ok(PluginKind::LV2 {
        input: ::livi::event::LV2AtomSequence::new(&features, 1024),
        outputs: [
            vec![0.0; features.max_block_length()],
            vec![0.0; features.max_block_length()],
        ],
        instance: unsafe {
            plugin.instantiate(features.clone(), 48000.0).expect("boop")
        },
        portList,
        features,
        world,
    })
}
