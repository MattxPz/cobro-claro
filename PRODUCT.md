# Producto

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Personas de Latinoamérica con suscripciones digitales, muchas cobradas en otra moneda. Usan
casi siempre un teléfono Android de gama media, a veces con mala conexión. Entran unos segundos
para responder tres preguntas: qué me van a cobrar, cuándo y cuánto es de verdad.

## Product Purpose

Avisar antes de cada cobro de una suscripción y mostrar su costo real en la moneda de la
persona. Funciona si la persona obtiene sus tres respuestas en segundos y ningún cobro la toma
por sorpresa.

## Positioning

La fecha del cobro y el costo real pesan lo mismo. El costo real incluye la conversión, los
impuestos del país y la comisión de la tarjeta, con su desglose.

## Operating Context

Consultas muy cortas y frecuentes, en el teléfono. Hablar de dinero preocupa a quien consulta.
Primero será una web y después una app de Android.

## Capabilities and Constraints

- El motor calcula próximos cobros, pruebas gratis por terminar, avisos, totales del mes, costo
  real, historial de precios y cuentas compartidas. La interfaz solo muestra resultados.
- Diez monedas: USD, ARS, COP, CLP, VES, MXN, PEN, BRL, UYU y BOB. CLP no usa decimales.
- Diez países con perfil de impuestos. Algunos porcentajes siguen sin verificar.
- La tasa de cambio tiene fecha y puede estar vieja. Su fuente debe citarse junto a ella.
- Las cuentas compartidas generan un texto para pedir el pago; la app no envía nada.
- Sin decidir: cómo se guardan las suscripciones y cómo se entregan los avisos.

## Brand Commitments

- Nombre: Cobro Claro.
- Tono claro y tranquilo, en español neutro.
- Código abierto con licencia MIT. Las tipografías también tienen licencia abierta y se guardan
  en el proyecto.

## Evidence on Hand

- Perfiles de impuestos con fuentes en `datos/paises.json`.
- No hay logotipo, usuarios, testimonios ni cifras de uso. No se inventan.

## Product Principles

- Responder qué, cuándo y cuánto antes que cualquier otra cosa.
- La fecha y el costo real se leen juntos.
- Decir lo que no se sabe: un dato ausente nunca se muestra como cero.
- Informar sin alarmar.
- Funcionar bien en un teléfono modesto y con mala conexión.

## Accessibility & Inclusion

Contraste WCAG AA, zonas táctiles de 44 px o más, foco visible, color nunca como única señal y
respeto a la preferencia de menos movimiento.
