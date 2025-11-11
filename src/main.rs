#!/usr/bin/env rust-script

use std::io::{self, Write};

fn main() {
    let cadena_predeterminada = "0105000000000005150000005b7bb0f398aa2245ad4a1ca451040000";

    print!("Ingrese la cadena hexadecimal (presione Enter para usar la predeterminada): ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error al leer la entrada");

    let cadena_hexadecimal = input.trim();
    let cadena_hexadecimal = if cadena_hexadecimal.is_empty() {
        cadena_predeterminada
    } else {
        cadena_hexadecimal
    };

    let bytes = hex::decode(cadena_hexadecimal).expect("Cadena hexadecimal inválida");

    let revision = bytes[0];
    let cantidad_subautoridades = bytes[1];

    let identificador = u64::from_be_bytes([
        0, 0, bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7]
    ]);

    let mut subautoridades = Vec::new();
    for i in 0..cantidad_subautoridades {
        let posicion = 8 + (i as usize) * 4;
        let subautoridad = u32::from_le_bytes([
            bytes[posicion],
            bytes[posicion + 1],
            bytes[posicion + 2],
            bytes[posicion + 3],
        ]);
        subautoridades.push(subautoridad.to_string());
    }

    let sid = format!("S-{}-{}", revision, identificador) +
        &subautoridades.iter().map(|s| format!("-{}", s)).collect::<String>();

    println!("{}", sid);
}
