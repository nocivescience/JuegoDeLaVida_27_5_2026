use std::thread;
use std::time::Duration;
const FILAS: usize =20;
const COLUMNAS: usize = 20; 

fn main() {
    let mut tablero = [[false; COLUMNAS]; FILAS];
    tablero[10][19] = true;
    tablero[10][20] = true;
    tablero[10][21] = true; 
    println!(":?", tablero);
}