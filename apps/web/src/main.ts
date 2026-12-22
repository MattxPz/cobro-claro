import { mount } from 'svelte';
import App from './App.svelte';
import init from './wasm/motor_wasm';

const destino = document.getElementById('app');

if (!destino) {
  throw new Error('No existe el elemento #app');
}

await init();

mount(App, { target: destino });
