macro_rules! mi_debug {
    ($x:expr) => {
        println!("El valor de {} es: {:?}", stringify!($x), $x);
    };
}

fn main() {
    let valor = 10;
    mi_debug!(valor); // Esto imprimirá: El valor de valor es: 10
}
