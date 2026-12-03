

// src-tauri/src/lib.rs

/// Comando que calcula la rentabilidad de la bicicleta.
#[tauri::command]
fn calcular_bicicleta(
    monto_ves: f64,
    tasa_bcv: f64,
    tasa_p2p: f64,
    spread_usdt: f64,
) -> Result<String, String> {
    // Validaciones básicas
    if monto_ves <= 0.0 || tasa_bcv <= 0.0 || tasa_p2p <= 0.0 || spread_usdt <= 0.0 {
        return Err("Todos los valores deben ser mayores a cero.".into());
    }

    // 1. Comprar USD con VES a tasa BCV
    let usd_comprados = monto_ves / tasa_bcv;

    // 2. Comprar USDT con esos USD (aplicando el spread)
    let usdt_obtenidos = usd_comprados / spread_usdt;

    // 3. Vender USDT por VES a tasa P2P
    let ves_finales = usdt_obtenidos * tasa_p2p;

    // 4. Calcular ganancia y rentabilidad
    let ganancia = ves_finales - monto_ves;
    let rentabilidad_porcentaje = (ganancia / monto_ves) * 100.0;

    // Formatear la respuesta para mostrarla en el frontend
    let resultado = format!(
        "Inversión inicial: {:.2} VES\n\
         USD obtenidos (BCV): {:.2} USD\n\
         USDT obtenidos: {:.2} USDT\n\
         VES finales (P2P): {:.2} VES\n\
         Ganancia neta: {:.2} VES\n\
         Rentabilidad: {:.2}%",
        monto_ves, usd_comprados, usdt_obtenidos, ves_finales, ganancia, rentabilidad_porcentaje
    );

    Ok(resultado)
}

/// Punto de entrada que arranca la app Tauri y registra los comandos.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![calcular_bicicleta])
        .run(tauri::generate_context!())
        .expect("error al ejecutar la aplicación Tauri");
}
