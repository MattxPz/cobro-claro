# Servidor de avisos por correo

Es opcional. Es un Worker de Cloudflare con una base D1, en `crates/correo`, que envía con Resend. Sin él,
la opción de correo no aparece en la app.

Antes de empezar, crea una cuenta en [Cloudflare](https://dash.cloudflare.com) y otra en
[Resend](https://resend.com). En Resend, verifica un dominio, deja apagado el seguimiento y crea una clave
que solo permita enviar.

En `crates/correo`:

1. Entra en tu cuenta y crea la base:

   ```sh
   npx wrangler login
   npx wrangler d1 create cobro-claro-correo
   ```

2. En `wrangler.toml`, agrega bajo `[[d1_databases]]` el `database_id` que muestra el comando y completa:
   - `DIRECCION_PUBLICA`: la dirección del Worker, por ejemplo
     `https://cobro-claro-correo.TU-SUBDOMINIO.workers.dev`.
   - `REMITENTE`: por ejemplo `Cobro Claro <hola@avisos.tudominio.com>`.
   - `ORIGENES`: las direcciones de tu web, separadas por comas.

3. Crea las tablas y publica:

   ```sh
   npx wrangler d1 migrations apply cobro-claro-correo --remote
   npx wrangler deploy
   ```

4. Guarda los secretos. `SECRETO` es un texto aleatorio de 32 caracteres o más:

   ```sh
   npx wrangler secret put RESEND_API_KEY
   npx wrangler secret put SECRETO
   ```

   No cambies `SECRETO` después: los enlaces de baja ya enviados dejarían de servir.

5. Compila la web con `VITE_SERVIDOR_CORREO` igual a la dirección del Worker. En GitHub Actions sale de la
   variable `SERVIDOR_CORREO` del repositorio.

El plan gratis de Resend permite 100 correos al día y 3.000 al mes. Los registros nuevos se cierran al
llegar al 80 %. Quien publique su propio servidor es responsable de esos datos y debe adaptar
[PRIVACIDAD.md](PRIVACIDAD.md).
