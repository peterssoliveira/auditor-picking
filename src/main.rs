fn main() {
    div(10, 10);
    div(12, 10);
    div(8, 10);
}
fn div(conferido: i32, esperado: i32) {
    let resultado = conferido - esperado;
    if resultado < 0 {
        println!("Faltando: {}", resultado);
    } else if resultado > 0 {
        println!("Sobrando: {}", resultado);
    } else {
        println!("Ok");
    }
}
