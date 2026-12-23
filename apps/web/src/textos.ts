const plural = (cantidad: number, uno: string, varios: string) =>
  `${cantidad} ${cantidad === 1 ? uno : varios}`;

const cobros = (cantidad: number) => plural(cantidad, 'cobro', 'cobros');

export const textos = {
  titulo: 'Cobro Claro',
  descripcion: 'Sabe qué te cobran, cuándo y cuánto es de verdad en tu moneda.',
  comisionTarjeta: 'Comisión de la tarjeta',
  pedirPago: (nombre: string, importe: string, servicio: string, fecha: string) =>
    `Hola, ${nombre}. Queda pendiente ${importe} de tu parte de ${servicio} (cobro del ${fecha}). ¿Me lo puedes enviar cuando tengas un momento? ¡Gracias!`,
  comun: {
    saltar: 'Ir al contenido',
    agregar: 'Agregar',
    guardar: 'Guardar',
    guardando: 'Guardando…',
    cancelar: 'Cancelar',
    editar: 'Editar',
    eliminar: 'Eliminar',
    volver: 'Volver',
    reintentar: 'Reintentar',
    cargando: 'Cargando tus datos…',
    calculando: 'Buscando la tasa…',
    sinCosto: 'Falta la tasa',
    abreOtraPestana: '(se abre en otra pestaña)',
    elegir: 'Elige una opción',
  },
  nav: {
    principal: 'Principal',
    cobros: 'Cobros',
    gastos: 'Gastos',
    compartidas: 'Compartidas',
    ajustes: 'Ajustes',
  },
  avisos: {
    sinInternet:
      'Sin internet. Tus datos están guardados aquí; la tasa puede ser de otro día.',
    sinTasa: (monedas: string) =>
      `No tenemos la tasa de ${monedas}, así que faltan costos. Escríbela en Ajustes.`,
    sinVerificar: (nombres: string, pais: string) =>
      `Los costos no incluyen ${nombres}: no hemos verificado el porcentaje de ${pais}. Si lo conoces, escríbelo en Ajustes.`,
    titulo: 'Avisos',
    versionNueva: 'Hay una versión nueva. Al actualizar, la página se recarga.',
    actualizar: 'Actualizar',
    despues: 'Después',
    irAjustes: 'Ir a Ajustes',
    paisSupuesto: (pais: string, moneda: string) => `Usamos ${pais} y ${moneda}.`,
    cambiarPais: 'Cambiar',
    parcial: (cantidad: number) =>
      cantidad === 1
        ? 'Falta sumar 1 cobro sin tasa'
        : `Falta sumar ${cantidad} cobros sin tasa`,
    tasa: (moneda: string, valor: string, fecha: string) =>
      `1 USD = ${valor} ${moneda}, tasa del ${fecha}.`,
    tasaVieja: (dias: number) => `Esta tasa tiene ${dias} días.`,
    fuente: (nombre: string) => `Fuente: ${nombre}.`,
    tasaTuya: 'La escribiste tú.',
    guardado: 'Guardado.',
  },
  errores: {
    abrir: 'No pudimos abrir tus datos',
    abrirDetalle:
      'El navegador no dejó leer lo guardado. Cierra otras pestañas de Cobro Claro y reintenta.',
    danados: 'Tus datos guardados no se pueden leer',
    danadosDetalle:
      'No los hemos tocado. Si tienes una copia de seguridad, impórtala para reemplazarlos.',
    versionNueva:
      'Los guardó una versión más nueva de Cobro Claro. Actualiza la app para abrirlos.',
    guardar:
      'No se guardó el cambio. Revisa que haya espacio en el teléfono y vuelve a intentarlo.',
    general: 'No pudimos hacer esa operación. Revisa los datos y vuelve a intentarlo.',
    noExiste: 'Esta suscripción ya no existe',
    noExisteDetalle: 'Puede que la hayas eliminado en otra pestaña.',
    pagina: 'No encontramos esta página',
    verCobros: 'Ver mis cobros',
    motor: {
      desbordamiento: 'El monto es demasiado grande. Escribe uno menor.',
      decimales: (moneda: string) =>
        `${moneda} no admite tantos decimales. Quita los que sobran.`,
      precioRepetido:
        'Ya hay un precio registrado desde ese día. Elige otra fecha o márcalo como corrección.',
      ciclo: 'Escribe cada cuánto se cobra, con un número mayor que cero.',
      fecha: 'La fecha no es válida. Elige otra.',
      tasa: (moneda: string) => `Falta la tasa de ${moneda}. Escríbela en Ajustes.`,
      cobroFuturo: 'Esa fecha aún no llega. Elige hoy o un día anterior.',
      cobroNoReciente:
        'Solo puedes ajustar el último cobro. Elige una fecha más reciente.',
      reanudacion: 'Elige una fecha posterior al último cobro que ya pagaste.',
      cobroSinCambio: 'Ese ya era el día previsto. No hay nada que ajustar.',
      cien: 'Los porcentajes deben sumar 100.',
      superan: 'Los montos fijos superan el cobro. Baja alguno.',
      monedaDistinta:
        'Los montos fijos están en otra moneda. Vuelve a definir el reparto.',
      pagoExcesivo: 'Ese pago es mayor que lo pendiente. Escribe un monto menor.',
      pagoInvalido: 'Escribe un monto mayor que cero.',
      repetido: 'Hay una persona repetida. Quita una.',
    },
  },
  primerUso: {
    titulo: 'Sabe qué te cobran antes de que pase',
    explica:
      'Dinos dónde vives y te mostramos cada cobro en tu moneda, con impuestos y comisión.',
    pais: 'País',
    moneda: 'Tu moneda',
    seguir: 'Continuar',
    saltar: 'Saltar por ahora',
    privado: 'Tus datos se quedan en este dispositivo.',
    primera: 'Agrega tu primera suscripción',
    ahoraNo: 'Ahora no',
  },
  inicio: {
    vacio: 'Aún no tienes cobros',
    vacioDetalle:
      'Agrega una suscripción y verás qué te cobran, cuándo y cuánto es de verdad.',
    agregarPrimera: 'Agregar suscripción',
    sinProximos: 'No tienes cobros próximos',
    sinProximosDetalle:
      'Tus suscripciones están pausadas o canceladas. Puedes verlas en Gastos.',
    titular: (cuando: string, importe: string) => `${cuando} te\u00a0cobran ${importe}`,
    titularCantidad: (cuando: string, cantidad: number) =>
      `${cuando} tienes ${cobros(cantidad)}`,
    hoy: 'Hoy',
    manana: 'Mañana',
    el: (fecha: string) => `El ${fecha}`,
    es: (nombre: string) => `Es ${nombre}.`,
    son: (cantidad: number) => `Son ${cobros(cantidad)}.`,
    pruebaHoy: 'Tu prueba gratis termina hoy: si no quieres seguir, cancela ya.',
    pruebaManana: 'Tu prueba gratis termina mañana: si no quieres seguir, cancela hoy.',
    pruebaDespues: 'Ese día termina tu prueba gratis.',
    comoCancelar: 'Ver cómo cancelar',
    verDetalle: 'Ver detalle',
    lista: (mes: string) => `Cobros de ${mes}`,
    hoyEs: (dia: string) => `Hoy, ${dia}`,
    finDeMes: (mes: string) => `Fin de ${mes}`,
    suma: (cantidad: number) =>
      cantidad === 0
        ? 'Sin cobros'
        : cantidad === 1
          ? 'Un cobro'
          : `Suma de los ${cantidad} cobros`,
    desglose: 'Desglose',
    notaPrueba: (cuando: string) => `Prueba gratis: termina ${cuando}`,
    hoyMinuscula: 'hoy',
    mananaMinuscula: 'mañana',
    elMinuscula: (fecha: string) => `el ${fecha}`,
    subio: (antes: string, ahora: string) => `Subió de ${antes} a ${ahora}`,
    verMes: (mes: string) => `Ver ${mes}`,
  },
  costo: {
    precioConvertido: 'Precio convertido',
    precio: 'Precio',
    cargo: (nombre: string, porcentaje: string) => `${nombre} (${porcentaje} %)`,
    incluido: 'ya incluido en el precio',
    incluidoTasa: 'ya incluido en la tasa',
    real: 'Costo real',
  },
  ciclos: {
    semanal: 'a la semana',
    mensual: 'al mes',
    anual: 'al año',
    dias: (cantidad: number) => (cantidad === 1 ? 'cada día' : `cada ${cantidad} días`),
    meses: (cantidad: number) => (cantidad === 1 ? 'al mes' : `cada ${cantidad} meses`),
  },
  categorias: {
    video: 'Video',
    musica: 'Música',
    juegos: 'Juegos',
    nube: 'Nube',
    trabajo: 'Trabajo',
    educacion: 'Educación',
    noticias: 'Lectura',
    bienestar: 'Bienestar',
    compras: 'Compras',
    hogar: 'Hogar y teléfono',
    otros: 'Otros',
  } as Record<string, string>,
  estados: { activa: 'Activa', pausada: 'Pausada', cancelada: 'Cancelada' },
  formulario: {
    agregar: 'Agregar suscripción',
    editar: (nombre: string) => `Editar ${nombre}`,
    nombre: 'Nombre',
    sugerencias: 'Servicios conocidos',
    hallados: (cantidad: number) => plural(cantidad, 'sugerencia', 'sugerencias'),
    precio: 'Precio',
    moneda: 'Moneda',
    ciclo: 'Se cobra',
    opcionesCiclo: {
      mensual: 'Cada mes',
      anual: 'Cada año',
      semanal: 'Cada semana',
      cada_n_meses: 'Cada varios meses',
      cada_n_dias: 'Cada varios días',
    },
    cuantosMeses: 'Cuántos meses',
    cuantosDias: 'Cuántos días',
    fecha: 'Fecha del primer cobro',
    fechaAyuda: '¿No la recuerdas? Usa la del último cobro.',
    siguiente: '¿Cuándo es el siguiente cobro?',
    siguienteTras: (fecha: string) => `Después del ${fecha}, ¿cuándo cobran?`,
    mismoDia: 'El mismo día cada mes',
    cada30: 'Cada 30 días',
    otraFecha: 'Otra fecha',
    otraFechaCampo: 'Fecha del siguiente cobro',
    notaPrepago:
      'Los planes prepago suelen cobrar cada 30 días; los pospago, el mismo día.',
    entendido: (ciclo: string, fechas: string) =>
      `Se cobra ${ciclo}. Después: ${fechas}.`,
    faltaSiguiente: 'Elige una fecha posterior a la anterior.',
    prueba: 'Empieza con una prueba gratis',
    pruebaAyuda: 'La prueba termina ese día.',
    incluye: 'El precio ya incluye impuestos',
    avanzado: 'Más opciones',
    categoria: 'Categoría',
    enlace: 'Enlace para cancelar',
    enlaceAyuda: 'La página donde se cancela el servicio.',
    estado: 'Estado',
    vuelta: '¿Cuándo te cobran de nuevo?',
    vueltaIgual: 'El mismo día de siempre',
    vueltaOtra: 'Otro día',
    vueltaFecha: 'Fecha del cobro con el que vuelve',
    vueltaAyuda: 'Los cobros siguientes se cuentan desde ese día.',
    vueltaPausa: 'Los cobros de la pausa no se cuentan ni crean deudas.',
    faltaVuelta: 'Elige la fecha en que te cobran de nuevo.',
    faltaNombre: 'Escribe el nombre del servicio.',
    faltaPrecio: 'Escribe el precio con números, por ejemplo 8,99.',
    faltaFecha: 'Elige la fecha del primer cobro.',
    enlaceInvalido: 'El enlace debe empezar con https:// o http://.',
    equivale: (importe: string) => `Se guardará como ${importe}.`,
    cambio: '¿Qué pasó con el precio?',
    cambioDetalle: (antes: string, ahora: string) => `Antes: ${antes}. Ahora: ${ahora}.`,
    correccion: 'Lo había escrito mal',
    correccionAyuda: 'Reemplaza el valor. No cuenta como aumento.',
    cambioReal: 'El servicio cambió el precio',
    cambioRealAyuda: 'Queda en el historial. Los cobros anteriores no cambian.',
    desde: 'Rige desde',
  },
  detalle: {
    proximo: 'Próximo cobro',
    otroDia: 'Me cobraron otro día',
    queDia: '¿Qué día te cobraron?',
    enLugarDe: (fecha: string) => `En lugar del ${fecha}.`,
    yElSiguiente: '¿Y los siguientes?',
    comoSiempre: 'Como siempre, solo cambió esta vez',
    ajustado: 'Fecha ajustada.',
    sinProximo: 'No hay próximos cobros porque no está activa.',
    prueba: 'Ese día termina la prueba gratis.',
    historial: 'Historial de precios',
    desde: (fecha: string) => `Desde el ${fecha}`,
    desdeAnterior: 'Desde el precio anterior',
    ultimos12: 'En los últimos 12 meses',
    sinCambios: 'Sin cambios',
    sinDatos: 'Sin datos',
    noComparables: (antes: string, ahora: string) =>
      `No se puede comparar: pasó de ${antes} a ${ahora}.`,
    porQue: 'Por qué cambió lo que pagas',
    porQueAyuda: 'Compara el precio convertido, sin impuestos ni comisión.',
    servicio: 'Por el servicio',
    cambio: 'Por el tipo de cambio',
    totalCambio: 'Cambio total',
    sinDesglose:
      'Aún no hay datos. Guardamos la tasa cuando abres Cobro Claro el día del cobro o hasta tres días después; con dos cobros podremos comparar.',
    entre: (antes: string, ahora: string) =>
      `Entre el cobro del ${antes} y el del ${ahora}.`,
    participantes: 'Quiénes la comparten',
    sola: 'La pagas tú.',
    compartir: 'Compartir',
    cambiarReparto: 'Cambiar reparto',
    etiquetaPaga: 'paga el cobro',
    repartoDesde: (fecha: string) => `Reparto vigente desde el ${fecha}.`,
    parteIgual: 'Parte igual',
    elResto: 'El resto',
    cancelarla: 'Cancelar el servicio',
    irACancelar: 'Abrir la página para cancelar',
    sinEnlace: 'Guarda aquí el enlace para cancelar y lo tendrás a mano.',
    agregarEnlace: 'Agregar enlace',
    eliminar: 'Eliminar suscripción',
    confirmarEliminar: (nombre: string) => `¿Eliminar ${nombre}?`,
    confirmarDetalle:
      'Se borran su historial y las deudas compartidas. No cancela el servicio y no se puede deshacer.',
  },
  compartir: {
    titulo: (nombre: string) => `Compartir ${nombre}`,
    explica: 'Dividimos el costo real de cada cobro, con impuestos y comisión.',
    yo: 'Tú',
    personas: 'Personas',
    agregarPersona: 'Nombre de la persona',
    agregar: 'Agregar persona',
    quitar: (nombre: string) => `Quitar a ${nombre}`,
    quitarBoton: 'Quitar',
    faltaNombre: 'Escribe un nombre.',
    repetida: 'Esa persona ya está en la lista.',
    paga: 'Quién paga el cobro',
    dividir: 'Cómo se divide',
    partes_iguales: 'Partes iguales',
    porcentajes: 'Porcentajes',
    montos_fijos: 'Montos fijos',
    porcentajeDe: (nombre: string) => `Porcentaje de ${nombre}`,
    montoDe: (nombre: string, moneda: string) => `Monto de ${nombre} en ${moneda}`,
    resto: 'Quien paga el cobro cubre el resto.',
    numero: 'Escribe un número.',
    desde: 'Desde qué fecha',
    desdeAyuda: 'Los cobros anteriores a esta fecha no cambian.',
    dejar: 'Para dejar de compartir, quita a las demás personas y guarda.',
  },
  avisosTelefono: {
    titulo: 'Avisos',
    explica:
      'El teléfono te avisa antes de cada cobro, aunque la app esté cerrada o sin internet.',
    activar: 'Activar avisos',
    desactivar: 'Desactivar avisos',
    probar: 'Enviar una prueba',
    pruebaEnviada: 'Prueba enviada. Mira la barra de notificaciones.',
    pruebaTitulo: 'Los avisos funcionan',
    pruebaCuerpo: 'Así te avisaremos antes de cada cobro.',
    comoPermitir:
      'El teléfono no permite los avisos. Para activarlos, abre los ajustes del teléfono, entra a Aplicaciones, Cobro Claro, Notificaciones y permítelas.',
    bloqueados: 'El teléfono está bloqueando tus avisos.',
    verComo: 'Ver cómo activarlos',
    fallo:
      'No pudimos programar los avisos. Cierra la app, ábrela otra vez y revisa aquí.',
    programados: (cantidad: number) =>
      cantidad === 0
        ? 'No hay avisos para los próximos 60 días.'
        : `${plural(cantidad, 'aviso programado', 'avisos programados')} para los próximos 60 días.`,
    dias: 'Cuándo avisar',
    anticipacion: (dias: number) =>
      dias === 0
        ? 'El mismo día'
        : dias === 1
          ? 'Un día antes'
          : dias === 7
            ? 'Una semana antes'
            : `${dias} días antes`,
    faltaDia: 'Deja al menos un día. Si no quieres avisos, desactívalos.',
    hora: 'A qué hora',
    horaAyuda: 'Puede llegar con unos minutos de diferencia.',
    mostrarMonto: 'Mostrar el monto en el aviso',
    mostrarMontoAyuda: 'También podría verse con la pantalla bloqueada.',
    cuales: 'Qué suscripciones avisan',
    advertencia:
      'Abre la app al menos cada dos meses para programar los siguientes. Si no llegan, revisa que el teléfono no limite la batería de Cobro Claro.',
    configurar: 'Configurar los avisos',
    canales: {
      cobros: { nombre: 'Cobros próximos', detalle: 'Avisa antes de cada cobro.' },
      pruebas: {
        nombre: 'Pruebas gratis',
        detalle: 'Avisa antes de que termine una prueba gratis.',
      },
    },
    cuando: (dias: number) =>
      dias === 0
        ? 'Hoy'
        : dias === 1
          ? 'Mañana'
          : dias === 7
            ? 'En una semana'
            : `En ${dias} días`,
    tituloCobro: (cuando: string, nombre: string) => `${cuando} te cobran ${nombre}`,
    tituloPrueba: (cuando: string, nombre: string) =>
      `${cuando} termina tu prueba gratis de ${nombre}`,
    cuerpo: (fecha: string) => `El cobro es el ${fecha}.`,
    cuerpoConMonto: (fecha: string, importe: string) =>
      `El ${fecha} te cobran ${importe}, costo estimado.`,
    cuerpoPrueba: (fecha: string) => `Si no quieres seguir, cancela antes del ${fecha}.`,
    cuerpoPruebaConMonto: (fecha: string, importe: string) =>
      `Si no quieres seguir, cancela antes del ${fecha}. Después te cobran ${importe}.`,
    subio: 'El precio subió desde el cobro anterior.',
    subioConMonto: (antes: string, ahora: string) => `Subió de ${antes} a ${ahora}.`,
  },
  correo: {
    explica:
      'La mañana anterior a cada cobro te escribimos un solo correo con los nombres de los servicios.',
    campo: 'Tu correo',
    invalido: 'Escribe un correo completo, por ejemplo ana@ejemplo.com.',
    guarda: 'El servidor guarda solo esto:',
    guardaCorreo: 'Tu correo.',
    guardaZona: (zona: string) => `Tu zona horaria: ${zona}.`,
    guardaAvisos: (cantidad: number) =>
      cantidad === 0
        ? 'La fecha y el nombre de tus avisos de los próximos 60 días. Hoy no hay ninguno.'
        : `La fecha y el nombre de ${plural(cantidad, 'aviso', 'avisos')} de los próximos 60 días.`,
    verAvisos: 'Ver qué avisos se envían',
    noGuarda: 'No enviamos precios, personas ni historial.',
    privacidad: 'Leer la política de privacidad',
    enviar: 'Enviarme la confirmación',
    enviando: 'Enviando…',
    pendiente: (correo: string) => `Falta confirmar ${correo}.`,
    pendienteDetalle:
      'Abre el mensaje que te enviamos y confirma. Revisa también el correo no deseado. Si no confirmas en 24 horas, borramos todo.',
    activo: (correo: string) => `Los avisos llegan a ${correo}.`,
    advertencia:
      'Abre la app al menos cada dos meses para enviar los siguientes. Si pasan 90 días sin abrirla, borramos tus datos del servidor.',
    sinSincronizar:
      'No pudimos actualizar tus avisos en el servidor. Lo intentaremos cuando vuelvas a abrir la app con internet.',
    vencido:
      'La solicitud venció sin confirmar y ya borramos los datos. Puedes pedir otra.',
    perdido:
      'Este dispositivo ya no envía avisos por correo: te diste de baja o los activaste en otro.',
    apagado: 'Avisos por correo desactivados. Borramos tus datos del servidor.',
    porBorrar:
      'Falta borrar tus datos del servidor. Lo haremos cuando haya internet; también puedes usar el enlace de baja de cualquier correo.',
    errores: {
      invalido:
        'El servidor no aceptó los datos. Revisa el correo y vuelve a intentarlo.',
      demasiadas: 'Hubo demasiados intentos desde tu red. Prueba mañana.',
      sin_cupo:
        'Hoy no podemos aceptar más correos: el servicio está cerca de su límite. Prueba mañana o usa el calendario.',
      sin_acceso: 'Este registro ya no existe. Vuelve a escribir tu correo.',
      sin_conexion:
        'No pudimos conectar con el servidor. Revisa tu internet y reintenta.',
      temporal: 'El servidor de correo no responde. Espera unos minutos y reintenta.',
    },
  },
  calendario: {
    titulo: 'Avisos en tu calendario',
    explica:
      'Descarga tus cobros de los próximos 12 meses y ábrelos con el calendario del teléfono. Él te avisará.',
    vacio: 'No tienes suscripciones activas para exportar.',
    cuando: 'Cuándo avisar',
    hora: 'A las 9 de la mañana.',
    anticipaciones: {
      '0': 'El mismo día',
      '1': 'Un día antes',
      '2': '2 días antes',
      '3': '3 días antes',
      '7': 'Una semana antes',
    },
    cuales: 'Qué suscripciones',
    elegirTodas: 'Elegir todas',
    quitarTodas: 'Quitar todas',
    exportar: 'Descargar calendario',
    archivo: 'cobro-claro-calendario',
    descargado: (cantidad: number) =>
      `Calendario descargado, con ${cobros(cantidad)}. Ábrelo para agregarlos.`,
    ninguna: 'Elige al menos una suscripción.',
    sinCobros: 'Las suscripciones elegidas no tienen cobros en los próximos 12 meses.',
    advertencia:
      'Si algo cambia, exporta otra vez; y revisa el aviso después de importar, porque algunos calendarios ignoran la alarma del archivo.',
    evento: (nombre: string, importe: string) => `${nombre}: ${importe}`,
    terminaPrueba: 'Termina la prueba gratis. Si no quieres seguir, cancela antes.',
    costoEstimado: (importe: string) => `Costo real estimado: ${importe}.`,
    sinCosto: 'Sin costo real: falta la tasa de cambio.',
    precio: (importe: string, ciclo: string) => `Precio: ${importe} ${ciclo}.`,
    sinImpuesto: (nombres: string) => `No incluye ${nombres}, sin verificar.`,
    abrir: 'Llevar los avisos a mi calendario',
  },
  gastos: {
    titulo: (mes: string) => `Gastos de ${mes}`,
    vacio: 'Agrega una suscripción para ver cuánto gastas al mes.',
    mes: 'Se cobra este mes',
    mensual: 'Equivalente mensual',
    mensualAyuda:
      'Lo que pagas repartido por mes, contando los planes anuales y semanales.',
    categorias: 'Por categoría',
    todas: 'Todas tus suscripciones, al mes',
    porcentaje: (valor: string) => `${valor} %`,
    casiNada: 'menos de 0,1 %',
    sinEquivalente: 'Aún no cobra',
  },
  compartidas: {
    titulo: 'Compartidas',
    vacio: 'Todavía no compartes ninguna suscripción',
    vacioDetalle: 'Abre una suscripción y elige Compartir. Aquí verás quién debe cuánto.',
    elegir: 'Elegir una suscripción',
    esperando: 'Todo listo. Las deudas aparecen el día de cada cobro.',
    saldos: 'Saldos',
    teDeben: 'Te deben',
    debes: 'Debes',
    debe: (nombre: string) => `${nombre} debe`,
    leDeben: (nombre: string) => `A ${nombre} le deben`,
    alDia: 'Todo está pagado.',
    pendientes: 'Pagos pendientes',
    deuda: (nombre: string, pagador: string) => `${nombre} le debe a ${pagador}`,
    debesA: (pagador: string) => `Le debes a ${pagador}`,
    teDebe: (nombre: string) => `${nombre} te debe`,
    cobro: (servicio: string, fecha: string) => `${servicio}, cobro del ${fecha}`,
    pagado: 'Marcar pagado',
    parcial: 'Pago parcial',
    parcialCorto: 'Parcial',
    copiar: 'Copiar mensaje',
    copiado: 'Mensaje copiado. Pégalo en la app que uses.',
    noCopiado: 'El navegador no dejó copiar. Selecciona el texto y cópialo a mano.',
    mensaje: 'Mensaje',
    cuanto: (nombre: string) => `Cuánto pagó ${nombre}`,
    registrar: 'Registrar pago',
    registrado: 'Pago registrado.',
    sinDividir: (servicio: string, fecha: string) =>
      `No pudimos dividir ${servicio}, cobro del ${fecha}.`,
    de: (nombre: string) => `de ${nombre}`,
    anterioresVer: (cantidad: number) => `Ver ${cantidad} más`,
  },
  ajustes: {
    titulo: 'Ajustes',
    lugar: 'País y moneda',
    tasas: 'Tasas de cambio',
    tasasNinguna: 'No necesitas tasas: todo está en tu moneda.',
    tasaDe: (moneda: string) => `Dólar en ${moneda}`,
    opcion: 'Cotización',
    automatica: (fecha: string) => `Automática, del ${fecha}.`,
    manual: (fecha: string) => `Escrita por ti el ${fecha}.`,
    escribir: 'Escribir otra tasa',
    valor: (moneda: string) => `1 USD en ${moneda}`,
    usarTasa: 'Usar esta tasa',
    volverAutomatica: 'Volver a la automática',
    tasaInvalida: 'Escribe la tasa con números, mayor que cero.',
    sinAutomatica: (moneda: string) =>
      `No hay tasa automática para ${moneda}. Escríbela aquí.`,
    noResponde: 'No pudimos consultar la tasa. Revisa tu internet o escríbela.',
    actualizar: 'Consultar de nuevo',
    porcentajes: 'Impuestos y comisión',
    porcentajeDe: (nombre: string) => `${nombre} (%)`,
    aplicar: (nombre: string) => `Aplicar ${nombre}`,
    verificado: (fecha: string) => `Verificado el ${fecha}.`,
    sinVerificar: 'Sin verificar. No se suma hasta que escribas el porcentaje.',
    tuyo: 'Porcentaje escrito por ti.',
    comisionAyuda:
      'Lo que cobra tu banco por comprar en otra moneda. Míralo en tu extracto.',
    porcentajeInvalido: 'Escribe un porcentaje con números, por ejemplo 19.',
    restaurar: 'Restaurar porcentajes',
    fuente: 'Ver fuente',
    estimaciones:
      'Los costos son estimaciones. Tu banco puede usar otra tasa u otros cargos.',
    tema: 'Tema',
    temas: { sistema: 'Como el sistema', claro: 'Claro', oscuro: 'Oscuro' },
    avisos: 'Avisos',
    avisosElegir: 'Elige cómo te avisamos. Puedes desactivar todo.',
    avisosNotificacion: 'Notificación del teléfono',
    avisosCorreo: 'Correo',
    avisosAyuda: 'Lleva tus cobros al calendario del teléfono para que te avise.',
    datos: 'Tus datos',
    datosAyuda:
      'Se guardan solo en este dispositivo. Exporta una copia de vez en cuando.',
    datosAyudaCorreo:
      'Se guardan en este dispositivo. El servidor de correo solo tiene tu correo, tu zona horaria y tus avisos. Exporta una copia de vez en cuando.',
    exportar: 'Exportar copia',
    exportada: 'Copia descargada.',
    importar: 'Importar copia',
    borrar: 'Borrar todos los datos',
    confirmarImportar: '¿Reemplazar tus datos?',
    confirmarImportarDetalle: (cantidad: number, actuales: number) =>
      `La copia tiene ${plural(cantidad, 'suscripción', 'suscripciones')}. Reemplaza todo lo que tienes ahora${actuales === 0 ? '' : `: ${plural(actuales, 'suscripción', 'suscripciones')}`}.`,
    reemplazar: 'Reemplazar',
    importada: 'Copia restaurada.',
    confirmarBorrar: '¿Borrar todos los datos?',
    confirmarBorrarDetalle:
      'Se borran suscripciones, deudas y ajustes de este dispositivo. No se puede deshacer.',
    confirmarBorrarConCorreo:
      'Se borran suscripciones, deudas y ajustes de este dispositivo, y te damos de baja de los avisos por correo. No se puede deshacer.',
    borrarTodo: 'Borrar todo',
    archivo: 'cobro-claro',
    copia: {
      no_es_json:
        'El archivo está dañado o no es una copia. No cambiamos nada. Prueba con otro.',
      no_es_copia:
        'Ese archivo no es una copia de Cobro Claro. No cambiamos nada. Elige otro.',
      version_nueva:
        'La copia viene de una versión más nueva. No cambiamos nada. Actualiza la app y reintenta.',
      datos_invalidos:
        'La copia tiene datos dañados. No cambiamos nada. Prueba con una copia anterior.',
    },
  },
} as const;
