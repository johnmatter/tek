use crate::*;
use tek_core::edn;
#[cfg(feature = "standalone_devices")]
use tek_sampler::*;
#[cfg(feature = "standalone_devices")]
use tek_plugin::*;

/// A track in the mixer.
pub struct MixerTrack {
    pub name:    String,
    pub ports:   JackPorts,
    pub devices: Vec<JackDevice>,
    //pub channels:          u8,
    //pub input_ports:       Vec<Port<AudioIn>>,
    //pub pre_gain_meter:    f64,
    //pub gain:              f64,
    //pub insert_ports:      Vec<Port<AudioOut>>,
    //pub return_ports:      Vec<Port<AudioIn>>,
    //pub post_gain_meter:   f64,
    //pub post_insert_meter: f64,
    //pub level:             f64,
    //pub pan:               f64,
    //pub output_ports:      Vec<Port<AudioOut>>,
    //pub post_fader_meter:  f64,
    //pub route:             String,
}

impl MixerTrack {

    const SYM_NAME:    &'static str = ":name";
    const SYM_GAIN:    &'static str = ":gain";
    const SYM_SAMPLER: &'static str = "sampler";
    const SYM_LV2:     &'static str = "lv2";

    pub fn from_edn <'a, 'e> (args: &[Edn<'e>]) -> Usually<Self> {
        let mut _gain = 0.0f64;
        let mut track = MixerTrack::new("", 0)?;
        #[allow(unused_mut)]
        let mut devices: Vec<JackDevice> = vec![];
        edn!(edn in args {
            Edn::Map(map) => {
                if let Some(Edn::Str(n)) = map.get(&Edn::Key(Self::SYM_NAME)) {
                    track.name = n.to_string();
                }
                if let Some(Edn::Double(g)) = map.get(&Edn::Key(Self::SYM_GAIN)) {
                    _gain = f64::from(*g);
                }
            },
            Edn::List(args) => match args.get(0) {
                // Add a sampler device to the track
                Some(Edn::Symbol(Self::SYM_SAMPLER)) => {
                    #[cfg(feature = "standalone_devices")]
                    devices.push(Sampler::from_edn(&args[1..])?);
                    #[cfg(not(feature = "standalone_devices"))]
                    panic!(
                        "unsupported in track {}: {:?}; tek_mixer not compiled with feature \"sampler\"",
                        &track.name,
                        args.get(0).unwrap()
                    )
                },
                // Add a LV2 plugin to the track.
                Some(Edn::Symbol(Self::SYM_LV2)) => {
                    #[cfg(feature = "standalone_devices")]
                    devices.push(LV2Plugin::from_edn(&args[1..])?);
                    #[cfg(not(feature = "standalone_devices"))]
                    panic!(
                        "unsupported in track {}: {:?}; tek_mixer not compiled with feature \"plugin\"",
                        &track.name,
                        args.get(0).unwrap()
                    )
                },
                None =>
                    panic!("empty list track {}", &track.name),
                _ =>
                    panic!("unexpected in track {}: {:?}", &track.name, args.get(0).unwrap())
            },
            _ => {}
        });
        for device in devices {
            track.add_device(device);
        }
        Ok(track)
    }

    pub fn new (name: &str, channels: usize) -> Usually<Self> {
        Ok(Self {
            name:    name.into(),
            ports:   JackPorts::default(),
            devices: vec![],
            //channels,
            //input_ports,
            //pre_gain_meter:    0.0,
            //gain:              0.0,
            //post_gain_meter:   0.0,
            //insert_ports,
            //return_ports,
            //post_insert_meter: 0.0,
            //level:             0.0,
            //pan:               0.0,
            //post_fader_meter:  0.0,
            //route:             "---".into(),
            //output_ports,
        })
        //let mut input_ports  = vec![];
        //let mut insert_ports = vec![];
        //let mut return_ports = vec![];
        //let mut output_ports = vec![];
        //for channel in 1..=channels {
            //input_ports.push(jack.register_port(&format!("{name} [input {channel}]"),   AudioIn::default())?);
            //output_ports.push(jack.register_port(&format!("{name} [out {channel}]"),    AudioOut::default())?);
            //let insert_port = jack.register_port(&format!("{name} [pre {channel}]"),    AudioOut::default())?;
            //let return_port = jack.register_port(&format!("{name} [insert {channel}]"), AudioIn::default())?;
            //jack.connect_ports(&insert_port, &return_port)?;
            //insert_ports.push(insert_port);
            //return_ports.push(return_port);
        //}
    }

    pub fn add_device (&mut self, device: JackDevice) {
        self.devices.push(device);
    }
}

//impl<W: Write> Input<TUI<W>, bool> for Mixer {
    //fn handle (&mut self, engine: &mut TUI<W>) -> Result<Option<bool>> {
        //Ok(None)
    //}
//

//impl<W: Write> Output<TUI<W>, [u16;2]> for Mixer {
    //fn render (&self, envine: &mut TUI<W>) -> Result<Option<[u16;2]>> {

        //let tracks_table = Columns::new()
            //.add(titles)
            //.add(input_meters)
            //.add(gains)
            //.add(gain_meters)
            //.add(pres)
            //.add(pre_meters)
            //.add(levels)
            //.add(pans)
            //.add(pan_meters)
            //.add(posts)
            //.add(routes)

        //Rows::new()
            //.add(Columns::new()
                //.add(Rows::new()
                    //.add("[Arrows]".bold())
                    //.add("Navigate"))
                //.add(Rows::new()
                    //.add("[+/-]".bold())
                    //.add("Adjust"))
                //.add(Rows::new()
                    //.add("[Ins/Del]".bold())
                    //.add("Add/remove track")))
            //.add(tracks_table)
            //.render(engine)
    //}
//}
