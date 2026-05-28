use std::thread;
use std::time::Duration;
const FILAS: usize =20;
const COLUMNAS: usize = 40; 

fn main() {
    let mut tablero = [[false; COLUMNAS]; FILAS];
    tablero[10][19] = true;
    tablero[10][20] = true;
    tablero[10][21] = true; 
    println!("{:?}", tablero);
    contar_vecinas(&tablero, 3, 4);
}

fn contar_vecinas(tablero: &[[bool;COLUMNAS]; FILAS], fila: usize, columna: usize) {
    let mut vivas = 0;
    for  i in 0..COLUMNAS {
        for j in 0..FILAS {
            let celula: bool = tablero[j][i];
            if celula{
                println!("hola mundillo");
                println!("{:?}, {:?}" , fila, columna);
            }else{
                println!("adios mundillo");
            }
        }
    };
    vivas;
}