import { mount } from 'svelte';
import { registrar } from './actualizacion.svelte';
import App from './App.svelte';
import './estilos/tokens.css';
import './estilos/base.css';
import init from './wasm/motor_wasm';

const destino = document.getElementById('app');

if (!destino) {
  throw new Error('No existe el elemento #app');
}

mount(App, { target: destino, props: { motor: init() } });

void registrar();
