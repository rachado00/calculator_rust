use std::io;
use std::io::Write;

fn finalizacao(partes: Vec<&str>) {
    let mut erro = false;
    let mut espera_numero = true;
    let mut resultado = 0.0;
    let mut operacao = 1;

    for parte in partes {
        match parte.trim().parse::<f32>() {
            Ok(n) => if !espera_numero {erro = true;break}
            else {
                match operacao {
                    1 => {resultado += n; espera_numero = false;},
                    2 => {resultado -= n; espera_numero = false;},
                    _ => println!("isso e impossivel"),
                }
            }
            Err(_) => if espera_numero {erro = true;break}
            else {
                match parte {
                    "+" => {operacao = 1; espera_numero = true},
                    "-" => {operacao = 2; espera_numero = true},
                    _ => {erro = true; break},
                }
            }
        }
    }

    if erro {println!("valor invalido")}
    else {println!("resultado: {resultado}")}
}

fn main() {
    println!("digite \"exit\" para sair.");

    loop{
        print!("cacule: ");
        io::stdout().flush().expect("falha ao limpar o buffer.");

        let mut r = String::new();
        io::stdin().read_line(&mut r).expect("falha ao ler a linha");
        let r = r.trim();

        if r == "exit" {
            break
        }

        //tokentização
        let partes: Vec<&str> = r.split_whitespace().collect();

        finalizacao(partes);
    }
}