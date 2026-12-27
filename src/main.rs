fn main() {
    println!("Auditor de Picking");
    let esperado = 10;
    println!("esperado:{}", esperado);
    let conferido = 10;
    println!("conferido:{}", conferido);
    let resultado = conferido - esperado;
    if resultado < 0 {
        println!("Faltando:{}", resultado);
    } else if resultado > 0 {
        println!("Sobrando:{}", resultado);
    } else {
        println!("Ok");
    }
}
