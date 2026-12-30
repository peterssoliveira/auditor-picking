use std::string;
struct Produto {
    codigo: String,
    descricao:String,
    quantidade:i32
}
#[derive(Debug, PartialEq)]
enum Leitura {
    Ok,
    Falta(i32),
    Sobra(i32),
}
fn main() {
    let batata = Produto{
        codigo:String::from("001"),
        descricao: String::from("Batata Frita"),
        quantidade:28
    };
    println!("Código do produto..:{}  Descrição..:{}  Quantidade..: {}",batata.codigo, batata.descricao, batata.quantidade);
    let leitura = div(23,batata.quantidade);
    match leitura {
        Leitura::Ok => println!("Tudo OK"),
        Leitura::Falta(caixas) => println!("Faltando: {} Caixas", caixas),
        Leitura::Sobra(sobrando) => println!("Sobrando: {} Caixas", sobrando),
    }
}
fn div(conferido: i32, esperado: i32) -> Leitura {
    let resultado = conferido - esperado;
    if resultado < 0 {
        Leitura::Falta(conferido - esperado)
    } else if resultado > 0 {
        Leitura::Sobra(conferido - esperado)
    } else {
        Leitura::Ok
    }
}
#[test]
fn teste_falta() {
    assert_eq!(div(10, 15), Leitura::Falta(-5));
}
#[test]
fn teste_sobra() {
    assert_eq!(div(15, 10), Leitura::Sobra(5));
}
#[test]
fn teste_ok() {
    assert_eq!(div(15, 15), Leitura::Ok);
}
