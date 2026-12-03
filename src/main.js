// src/main.js
import { invoke } from '@tauri-apps/api/core';

const form = document.getElementById('bicicleta-form');
const resultadoPre = document.getElementById('resultado');

form.addEventListener('submit', async (event) => {
  event.preventDefault(); // Evita que la página se recargue

  // Obtener valores del formulario
  const montoVes = parseFloat(document.getElementById('monto-ves').value);
  const tasaBcv = parseFloat(document.getElementById('tasa-bcv').value);
  const tasaP2p = parseFloat(document.getElementById('tasa-p2p').value);
  const spreadUsdt = parseFloat(document.getElementById('spread-usdt').value);

  // Validación rápida en el frontend
  if (isNaN(montoVes) || isNaN(tasaBcv) || isNaN(tasaP2p) || isNaN(spreadUsdt)) {
    resultadoPre.textContent = 'Por favor, ingresa números válidos en todos los campos.';
    return;
  }

  try {
    // Invocar el comando de Rust
    const respuesta = await invoke('calcular_bicicleta', {
      montoVes: montoVes,
      tasaBcv: tasaBcv,
      tasaP2p: tasaP2p,
      spreadUsdt: spreadUsdt,
    });

    // Mostrar el resultado formateado
    resultadoPre.textContent = respuesta;
  } catch (error) {
    resultadoPre.textContent = `Error: ${error}`;
  }
});