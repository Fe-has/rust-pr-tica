use std::env;

fn main() {
    // Coleta os argumentos da linha de comando
    let args: Vec<String> = env::args().collect();

    // Verifica se há exatamente 4 argumentos (programa, num1, op, num2)
    if args.len() != 4 {
        eprintln!("Uso: {} <num1> <op> <num2>", args[0]);
        eprintln!("Exemplo: {} 5 + 3", args[0]);
        return;
    }

    // Tenta parsear o primeiro número
    let num1: f64 = match args[1].parse() {
        Ok(n) => n,
        Err(_) => {
            eprintln!("Erro: '{}' não é um número válido", args[1]);
            return;
        }
    };

    // Obtém a operação
    let op = &args[2];

    // Tenta parsear o segundo número
    let num2: f64 = match args[3].parse() {
        Ok(n) => n,
        Err(_) => {
            eprintln!("Erro: '{}' não é um número válido", args[3]);
            return;
        }
    };

    // Executa a operação e calcula o resultado
    let resultado = match op.as_str() {
        "+" => num1 + num2,
        "-" => num1 - num2,
        "*" => num1 * num2,
        "/" => {
            if num2 == 0.0 {
                eprintln!("Erro: Divisão por zero");
                return;
            }
            num1 / num2
        }
        _ => {
            eprintln!("Erro: Operação '{}' inválida", op);
            return;
        }
    };

    println!("Resultado: {}", resultado);
}

