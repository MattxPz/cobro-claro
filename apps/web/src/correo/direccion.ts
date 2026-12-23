export function leerServidor(texto: string | undefined): string | null {
  if (!texto || !URL.canParse(texto)) {
    return null;
  }
  const { protocol, hostname, origin } = new URL(texto);
  const local = hostname === 'localhost' || hostname === '127.0.0.1';
  return protocol === 'https:' || (protocol === 'http:' && local) ? origin : null;
}
