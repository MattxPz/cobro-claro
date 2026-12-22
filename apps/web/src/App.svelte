<script lang="ts">
  import { textos } from './textos';
  import { saludo } from './wasm/motor_wasm';

  const mensaje = saludo();
</script>

<main>
  <h1>{textos.titulo}</h1>
  <p>{mensaje}</p>
</main>
