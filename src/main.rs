use std::thread;
use std::time::Duration;
const FILAS: usize = 20;
const COLUMNAS: usize = 40;

fn main() {
    let mut tablero = [[false; COLUMNAS]; FILAS];
    tablero[10][19] = true;
    tablero[10][20] = true;
    tablero[10][21] = true;
    tablero[1][20] = true;
    tablero[9][20] = true;
    loop {
        print!("{}[2J{}[1;1H", 27 as char, 27 as char);
        for fila in 0..FILAS {
            for col in 0.. COLUMNAS {
                if tablero[fila][col] {
                    print!("LL");
                }else{
                    print!(" ")
                }
            }
            println!();
        }
        let mut siguiente_tablero= tablero;
        for r in 0..FILAS {
            for c in 0..COLUMNAS {
                let vecinas_vivas = contar_vecinas(&tablero, r, c );
                if tablero[r][c] {
                    if vecinas_vivas< 2 || vecinas_vivas> 3 {
                        siguiente_tablero[r][c] = false;
                    }
                } else {
                    if vecinas_vivas == 3 {
                        siguiente_tablero[r][c] = true;
                    }
                }
            }
        }
        tablero= siguiente_tablero;
        thread::sleep(Duration::from_millis((200)));
    }
}

fn contar_vecinas(tablero: &[[bool; COLUMNAS]; FILAS], fila: usize, columna: usize) -> u8 {
    let mut vivas = 0;
    for i in -1..=1 {
        for j in -1..=1 {
            if i == 0 && j == 0 {
                continue;
            } // ignora la celula central (ella misma)
            let nueva_fila = fila as i32 + i;
            let nueva_col = columna as i32 + j;
            if nueva_fila >= 0
                && nueva_fila < FILAS as i32
                && nueva_col >= 0
                && nueva_col < COLUMNAS as i32
            {
                if tablero[nueva_fila as usize][nueva_col as usize] {
                    vivas += 1;
                    contar_vecinas;
                }
            }
        }
    }
    vivas
}
