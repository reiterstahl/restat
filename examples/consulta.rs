//! Consulta las cuentas de esta máquina e imprime la cuota, sin ventana.
use restat::{cli, profiles, quota};

fn main() {
    let mut accounts = vec![];
    profiles::discover(&mut accounts, &profiles::home());
    for a in std::env::args().skip(1) {
        // proveedor=carpeta, para probar un perfil suelto
        let (p, dir) = a.split_once('=').expect("proveedor=carpeta");
        let provider = if p == "codex" { quota::Provider::Codex } else { quota::Provider::Claude };
        accounts.push(profiles::Account { provider, dir: dir.into(), name: a.clone(), hidden: false, primary: false });
    }
    let jobs: Vec<_> = accounts.into_iter().map(|a| std::thread::spawn(move || (a.name.clone(), cli::read(&a)))).collect();
    for j in jobs {
        println!("{:?}", j.join().unwrap());
    }
}
