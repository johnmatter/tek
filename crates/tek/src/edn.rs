#![allow(unused)]

use crate::*;
pub use clojure_reader::edn::Edn;
//pub use clojure_reader::{edn::{read, Edn}, error::Error as EdnError};

pub trait FromEdn<C>: Sized {
    const ID: &'static str;
    fn from_edn <'e> (context: C, expr: &[Edn<'e>]) -> Usually<Self>;
}

/// Implements the [FromEdn] trait.
#[macro_export] macro_rules! from_edn {
    (|$context:pat = $Context:ty, $id:expr, $args:ident| -> $T:ty $body:block) => {
        impl FromEdn<$Context> for $T {
            const ID: &'static str = $id;
            fn from_edn <'e> ($context: $Context, $args: &[Edn<'e>]) -> Usually<Self> {
                $body
            }
        }
    }
}

/// EDN parsing helper.
#[macro_export] macro_rules! edn {
    ($edn:ident { $($pat:pat => $expr:expr),* $(,)? }) => {
        match $edn { $($pat => $expr),* }
    };
    ($edn:ident in $args:ident { $($pat:pat => $expr:expr),* $(,)? }) => {
        for $edn in $args {
            edn!($edn { $($pat => $expr),* })
        }
    };
}

from_edn!(|jack = &Arc<RwLock<JackClient>>, "sampler", args| -> crate::Sampler {
    let mut name = String::new();
    let mut dir  = String::new();
    let mut samples = BTreeMap::new();
    edn!(edn in args {
        Edn::Map(map) => {
            if let Some(Edn::Str(n)) = map.get(&Edn::Key(":name")) {
                name = String::from(*n);
            }
            if let Some(Edn::Str(n)) = map.get(&Edn::Key(":dir")) {
                dir = String::from(*n);
            }
        },
        Edn::List(args) => match args.get(0) {
            Some(Edn::Symbol("sample")) => {
                let (midi, sample) = MidiSample::from_edn((jack, &dir), &args[1..])?;
                if let Some(midi) = midi {
                    samples.insert(midi, sample);
                } else {
                    panic!("sample without midi binding: {}", sample.read().unwrap().name);
                }
            },
            _ => panic!("unexpected in sampler {name}: {args:?}")
        },
        _ => panic!("unexpected in sampler {name}: {edn:?}")
    });
    let midi_in = jack.read().unwrap().client().register_port("in", MidiIn::default())?;
    Ok(Self {
        jack:        jack.clone(),
        name:        name.into(),
        mapped:      samples,
        unmapped:    Default::default(),
        voices:      Default::default(),
        buffer:      Default::default(),
        audio_outs:  vec![],
        output_gain: 0.,
        midi_in,
    })
});

type MidiSample = (Option<u7>, Arc<RwLock<crate::Sample>>);

from_edn!(|(jack, dir) = (&Arc<RwLock<JackClient>>, &str), "sample", args| -> MidiSample {
    let mut name = String::new();
    let mut file = String::new();
    let mut midi = None;
    let mut start = 0usize;
    edn!(edn in args {
        Edn::Map(map) => {
            if let Some(Edn::Str(n)) = map.get(&Edn::Key(":name")) {
                name = String::from(*n);
            }
            if let Some(Edn::Str(f)) = map.get(&Edn::Key(":file")) {
                file = String::from(*f);
            }
            if let Some(Edn::Int(i)) = map.get(&Edn::Key(":start")) {
                start = *i as usize;
            }
            if let Some(Edn::Int(m)) = map.get(&Edn::Key(":midi")) {
                midi = Some(u7::from(*m as u8));
            }
        },
        _ => panic!("unexpected in sample {name}"),
    });
    let (end, data) = Sample::read_data(&format!("{dir}/{file}"))?;
    Ok((midi, Arc::new(RwLock::new(crate::Sample {
        name,
        start,
        end,
        channels: data,
        rate: None
    }))))
});

//impl ArrangerScene {

    ////TODO
    ////pub fn from_edn <'a, 'e> (args: &[Edn<'e>]) -> Usually<Self> {
        ////let mut name  = None;
        ////let mut clips = vec![];
        ////edn!(edn in args {
            ////Edn::Map(map) => {
                ////let key = map.get(&Edn::Key(":name"));
                ////if let Some(Edn::Str(n)) = key {
                    ////name = Some(*n);
                ////} else {
                    ////panic!("unexpected key in scene '{name:?}': {key:?}")
                ////}
            ////},
            ////Edn::Symbol("_") => {
                ////clips.push(None);
            ////},
            ////Edn::Int(i) => {
                ////clips.push(Some(*i as usize));
            ////},
            ////_ => panic!("unexpected in scene '{name:?}': {edn:?}")
        ////});
        ////Ok(ArrangerScene {
            ////name:  Arc::new(name.unwrap_or("").to_string().into()),
            ////color: ItemColor::random(),
            ////clips,
        ////})
    ////}
//}
