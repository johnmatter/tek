//! Project file format.
//!
//! This module `impl`s the `from_edn`, `load_edn`, etc. methods
//! of structs that are defined in other modules. See:
//!
//! * [App::from_edn]
//! * [App::load_edn]
//! * [App::load_edn_one]
//! * [Scene::load_edn]
//! * [Track::load_edn]
//! * [Phrase::load_edn]
//! * [Sampler::load_edn]
//! * [Sample::load_edn]
//! * [LV2Plugin::load_edn]

use crate::*;
use clojure_reader::{edn::{read, Edn}, error::Error as EdnError};

/// EDN parsing helper.
macro_rules! edn {
    ($edn:ident { $($pat:pat => $expr:expr),* $(,)? }) => {
        match $edn { $($pat => $expr),* }
    };
    ($edn:ident in $args:ident { $($pat:pat => $expr:expr),* $(,)? }) => {
        for $edn in $args {
            edn!($edn { $($pat => $expr),* })
        }
    };
}

impl App {
    pub fn from_edn (src: &str) -> Usually<Self> {
        let mut app = Self::new()?;
        app.load_edn(src)?;
        Ok(app)
    }
    pub fn load_edn (&mut self, mut src: &str) -> Usually<&mut Self> {
        loop {
            match read(src) {
                Ok((edn, rest)) => {
                    self.load_edn_one(edn)?;
                    if rest.len() > 0 {
                        src = rest;
                    } else {
                        break
                    }
                },
                Err(EdnError { ptr: None, .. }) => {
                    break
                },
                Err(e) => {
                    panic!("{e:?}");
                },
            }
        }
        Ok(self)
    }
    fn load_edn_one <'e> (&mut self, edn: Edn<'e>) -> Usually<()> {
        match edn {
            Edn::List(items) => {
                match items.get(0) {
                    Some(Edn::Symbol("bpm")) => {
                        match items.get(1) {
                            Some(Edn::Int(b)) =>
                                self.transport.timebase.set_bpm(*b as f64),
                            Some(Edn::Double(b)) =>
                                self.transport.timebase.set_bpm(f64::from(*b)),
                            _ => panic!("unspecified bpm")
                        }
                    },
                    Some(Edn::Symbol("scene")) => {
                        tek_sequencer::Scene::load_edn(self, &items[1..])?;
                    },
                    Some(Edn::Symbol("track")) => {
                        tek_mixer::Track::load_edn(self, &items[1..])?;
                    },
                    Some(Edn::Symbol("midi-in")) => {
                        self.midi_ins = items[1..].iter().map(|x|match x {
                            Edn::Str(n) => n.to_string(),
                            _ => panic!("unexpected midi-in")
                        }).collect::<Vec<_>>();
                    },
                    Some(Edn::Symbol("audio-out")) => {
                        let client = self.client();
                        self.audio_outs = items[1..].iter().map(|x|match x {
                            Edn::Str(n) => n.to_string(),
                            _ => panic!("unexpected midi-in")
                        }).collect::<Vec<_>>()
                            .iter()
                            .map(|name|client
                                .ports(Some(name), None, PortFlags::empty())
                                .get(0)
                                .map(|name|client.port_by_name(name)))
                            .flatten()
                            .filter_map(|x|x)
                            .map(Arc::new)
                            .collect();
                    },
                    _ => panic!("unexpected edn: {:?}", items.get(0))
                }
            },
            _ => {
                panic!("unexpected edn: {edn:?}");
            }
        }
        Ok(())
    }
}


impl Phrase {
    fn load_edn <'e> (ppq: usize, args: &[Edn<'e>]) -> Usually<Self> {
        let mut phrase = Self::default();
        let mut name   = String::new();
        let mut beats  = 0usize;
        let mut steps  = 0usize;
        edn!(edn in args {
            Edn::Map(map) => {
                if let Some(Edn::Str(n)) = map.get(&Edn::Key(":name")) {
                    name = String::from(*n);
                }
                if let Some(Edn::Int(b)) = map.get(&Edn::Key(":beats")) {
                    beats = *b as usize;
                    phrase.length = ppq * beats;
                    for _ in phrase.notes.len()..phrase.length {
                        phrase.notes.push(Vec::with_capacity(16))
                    }
                }
                if let Some(Edn::Int(s)) = map.get(&Edn::Key(":steps")) {
                    steps = *s as usize;
                }
            },
            Edn::List(args) => {
                let time = (match args.get(0) {
                    Some(Edn::Key(text)) => text[1..].parse::<f64>()?,
                    Some(Edn::Int(i))       => *i as f64,
                    Some(Edn::Double(f))    => f64::from(*f),
                    _ => panic!("unexpected in phrase '{name}': {:?}", args.get(0)),
                } * beats as f64 * ppq as f64 / steps as f64) as usize;
                for edn in args[1..].iter() {
                    match edn {
                        Edn::List(args) => if let (
                            Some(Edn::Int(key)),
                            Some(Edn::Int(vel)),
                        ) = (
                            args.get(0),
                            args.get(1),
                        ) {
                            let (key, vel) = (
                                u7::from((*key as u8).min(127)),
                                u7::from((*vel as u8).min(127)),
                            );
                            phrase.notes[time].push(MidiMessage::NoteOn { key, vel })
                        } else {
                            panic!("unexpected list in phrase '{name}'")
                        },
                        _ => panic!("unexpected in phrase '{name}': {edn:?}")
                    }
                }
            },
            _ => panic!("unexpected in phrase '{name}': {edn:?}"),
        });
        phrase.name = name;
        Ok(phrase)
    }
}
