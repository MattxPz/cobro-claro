export const textos = {
  titulo: 'Cobro Claro',
  comisionTarjeta: 'Comisión de la tarjeta',
  pedirPago: (nombre: string, importe: string, servicio: string, fecha: string) =>
    `Hola, ${nombre}. Queda pendiente ${importe} de tu parte de ${servicio} (cobro del ${fecha}). ¿Me lo puedes enviar cuando tengas un momento? ¡Gracias!`,
} as const;
