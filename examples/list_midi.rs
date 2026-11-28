
use midir::{MidiInput, MidiOutput};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    println!("================================");
    println!("       CUBE BABY MIDI SCANNER");
    println!("================================");

    // Listar portas MIDI de entrada
    println!("\n--- PORTAS MIDI DE ENTRADA ---");

    let midi_in = MidiInput::new("CubeControl Scanner")?;
    let input_ports = midi_in.ports();

    if input_ports.is_empty() {
        println!("Nenhuma porta de entrada encontrada.");
    }

    for (i, port) in input_ports.iter().enumerate() {
        let name = midi_in.port_name(port)?;
        println!("[{}] {}", i, name);
    }

    // Listar portas MIDI de saída
    println!("\n--- PORTAS MIDI DE SAIDA ---");

    let midi_out = MidiOutput::new("CubeControl Scanner")?;
    let output_ports = midi_out.ports();

    if output_ports.is_empty() {
        println!("Nenhuma porta de saida encontrada.");
    }

    for (i, port) in output_ports.iter().enumerate() {
        let name = midi_out.port_name(port)?;
        println!("[{}] {}", i, name);
    }

    println!("\n================================");
    println!("Scanner finalizado.");
    println!("Nenhuma mensagem MIDI foi enviada.");
    
    Ok(())
}
