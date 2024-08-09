use crate::*;
use tek_core::edn;

/// TODO: A track in the mixer. (Integrate with [crate::model::Track]?)
pub struct MixerTrack {
    pub name:              String,
    pub channels:          u8,
    pub input_ports:       Vec<Port<AudioIn>>,
    pub pre_gain_meter:    f64,
    pub gain:              f64,
    pub insert_ports:      Vec<Port<AudioOut>>,
    pub return_ports:      Vec<Port<AudioIn>>,
    pub post_gain_meter:   f64,
    pub post_insert_meter: f64,
    pub level:             f64,
    pub pan:               f64,
    pub output_ports:      Vec<Port<AudioOut>>,
    pub post_fader_meter:  f64,
    pub route:             String,
}

impl MixerTrack {
    pub fn new (jack: &Client, channels: u8, name: &str) -> Usually<Self> {
        let mut input_ports  = vec![];
        let mut insert_ports = vec![];
        let mut return_ports = vec![];
        let mut output_ports = vec![];
        for channel in 1..=channels {
            input_ports.push(jack.register_port(&format!("{name} [input {channel}]"),   AudioIn::default())?);
            output_ports.push(jack.register_port(&format!("{name} [out {channel}]"),    AudioOut::default())?);
            let insert_port = jack.register_port(&format!("{name} [pre {channel}]"),    AudioOut::default())?;
            let return_port = jack.register_port(&format!("{name} [insert {channel}]"), AudioIn::default())?;
            jack.connect_ports(&insert_port, &return_port)?;
            insert_ports.push(insert_port);
            return_ports.push(return_port);
        }
        Ok(Self {
            name:              name.into(),
            channels,
            input_ports,
            pre_gain_meter:    0.0,
            gain:              0.0,
            post_gain_meter:   0.0,
            insert_ports,
            return_ports,
            post_insert_meter: 0.0,
            level:             0.0,
            pan:               0.0,
            post_fader_meter:  0.0,
            route:             "---".into(),
            output_ports,
        })
    }
}

impl MixerTrack {
    fn load_edn <'a, 'e> (app: &'a mut App, args: &[Edn<'e>]) -> Usually<&'a mut Self> {
        let ppq = app.transport.ppq();
        let mut name = None;
        let mut _gain = 0.0f64;
        let mut devices: Vec<JackDevice> = vec![];
        edn!(edn in args {
            Edn::Map(map) => {
                if let Some(Edn::Str(n)) = map.get(&Edn::Key(":name")) {
                    name = Some(*n);
                }
                if let Some(Edn::Double(g)) = map.get(&Edn::Key(":gain")) {
                    _gain = f64::from(*g)
                }
            },
            Edn::List(args) => match args.get(0) {
                Some(Edn::Symbol("sampler")) => {
                    devices.push(Sampler::load_edn(&args[1..])?)
                },
                Some(Edn::Symbol("lv2")) => {
                    devices.push(LV2Plugin::load_edn(&args[1..])?)
                },
                None => panic!("empty list track {}",
                    name.unwrap_or("")
                ),
                _ => panic!("unexpected in track {}: {:?}",
                    name.unwrap_or(""),
                    args.get(0).unwrap()
                )
            },
            _ => {}
        });
        let track = app.arranger.track_add(name)?;
        for device in devices { track.add_device(device)?; }
        Ok(track)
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
