enum Leitura{
    Ok,
    Falta(i32),
    Sobra(i32)
}
fn main(){
    let leitura=div(30,42);
    match leitura {
        Leitura::Ok => println!("Tudo OK"),
        Leitura::Falta(caixas) => println!("Faltando: {} Caixas", caixas),
        Leitura::Sobra(sobrando) => println!("Sobrando: {} Caixas", sobrando)
    }
}
fn div(conferido: i32, esperado: i32)->Leitura {
    let resultado = conferido - esperado;
    if resultado < 0 {
        Leitura::Falta(conferido-esperado)
    } else if resultado > 0 {
        Leitura::Sobra(conferido-esperado)
    } else {
        Leitura::Ok
    }
}
