use std::io;
fn main() {
    println!("===== Calculando em Rust =====");

    println!("Escolha a operação:");
    println!("1 → Soma");
    println!("2 → Subtração");
    println!("3 → Multiplicação");
    println!("4 → Divisão");

    let mut operacao = String::new();
    io::stdin()
        .read_line(&mut operacao)
        .expect("Erro ao ler operação");

    println!("informe o primeiro valor:");

    let mut op1 = String::new();
    io::stdin()
        .read_line(&mut op1)
        .expect("Erro ao ler entrada");

    println!("informe o segundo valor:");

    let mut op2 = String::new();
    io::stdin()
        .read_line(&mut op2)
        .expect("Erro ao ler entrada");

    let op1: f64 = op1.trim().parse().expect("Número Inválido");
    let op2: f64 = op2.trim().parse().expect("Número Inválido");

    let resultado = match operacao.trim() {
        "1" => op1 + op2,
        "2" => op1 - op2,
        "3" => op1 * op2,
        "4" => op1 / op2,
        _ => {
            println!("Operação Inválida");
            return;
        }
    };

    println!("Resultado: {}", resultado);
}
