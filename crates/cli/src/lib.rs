#[allow(unused_imports)] use std::sync::Arc;
#[allow(unused_imports)] use clap::{self, Parser};
#[allow(unused_imports)] use tek::{*, jack::*};

fn connect_from (jack: &JackClient, input: &Port<MidiIn>, ports: &[String]) -> Usually<()> {
    for port in ports.iter() {
        if let Some(port) = jack.port_by_name(port).as_ref() {
            jack.client().connect_ports(port, input)?;
        } else {
            panic!("Missing MIDI output: {port}. Use jack_lsp to list all port names.");
        }
    }
    Ok(())
}

fn connect_to (jack: &JackClient, output: &Port<MidiOut>, ports: &[String]) -> Usually<()> {
    for port in ports.iter() {
        if let Some(port) = jack.port_by_name(port).as_ref() {
            jack.client().connect_ports(output, port)?;
        } else {
            panic!("Missing MIDI input: {port}. Use jack_lsp to list all port names.");
        }
    }
    Ok(())
}

#[test] fn verify_sequencer_cli () {
    use clap::CommandFactory;
    SequencerCli::command().debug_assert();
}
