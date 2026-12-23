export function leerHuella(texto = '') {
  const huella = texto
    .replace(/^\s*SHA-?256\s*:/i, '')
    .replace(/[\s:]/g, '')
    .toLowerCase();
  if (huella !== '' && !/^[0-9a-f]{64}$/.test(huella)) {
    throw new Error(
      'La variable ANDROID_HUELLA_FIRMA no contiene una huella SHA-256: son 64 números y letras de la a a la f. Corrígela o bórrala',
    );
  }
  return huella;
}
