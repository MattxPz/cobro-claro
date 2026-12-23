<script lang="ts" module>
  const trazos = {
    reloj: 'M12 3.5a8.5 8.5 0 1 1 0 17 8.5 8.5 0 0 1 0-17ZM12 7.5V12l3 2',
    sube: 'M12 19V5M6 11l6-6 6 6',
    abre: 'm7 10 5 5 5-5',
    volver: 'm14 6-6 6 6 6',
    mas: 'M12 5v14M5 12h14',
    alerta: 'M12 3.5a8.5 8.5 0 1 1 0 17 8.5 8.5 0 0 1 0-17ZM12 8v4.500M12 15.800v.200',
    sinInternet:
      'M4 4l16 16M8.500 15.500a5 5 0 0 1 5.500-1M5.500 12.500a9 9 0 0 1 4-2.300M2.500 9.500A13 13 0 0 1 6 7.200M11 6a13 13 0 0 1 10.500 3.500M15 10.500a9 9 0 0 1 3.500 2M12 19v.100',
    hecho: 'm5 12.500 4.500 4.500L19 7.500',
    cobros: 'M4 6h16M4 12h16M4 18h9',
    gastos: 'M4 20h16M7 16v-4M12 16V5M17 16V9',
    compartidas:
      'M9 5.500a3.500 3.500 0 1 1 0 7 3.500 3.500 0 0 1 0-7ZM3 19c.500-3.500 3-5 6-5s5.500 1.500 6 5M16 5.800a3.500 3.500 0 0 1 0 6.400M18 14.500c1.700.800 2.700 2.300 3 4.500',
    ajustes:
      'M4 8h9.500M18.500 8H20M4 16h1.500M10.500 16H20M16 5.500a2.500 2.500 0 1 1 0 5 2.500 2.500 0 0 1 0-5ZM8 13.500a2.500 2.500 0 1 1 0 5 2.500 2.500 0 0 1 0-5Z',
  };
  export type NombreIcono = keyof typeof trazos;
</script>

<script lang="ts">
  const { nombre, clase = '' }: { nombre: NombreIcono; clase?: string } = $props();
</script>

<svg class="icono {clase}" viewBox="0 0 24 24" aria-hidden="true">
  <path d={trazos[nombre]} />
</svg>

<style>
  .icono {
    width: 1.25em;
    height: 1.25em;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
    flex: none;
  }
</style>
