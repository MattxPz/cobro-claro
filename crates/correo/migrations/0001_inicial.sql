CREATE TABLE personas (
  id TEXT NOT NULL PRIMARY KEY,
  correo TEXT NOT NULL,
  zona TEXT NOT NULL,
  clave TEXT NOT NULL,
  confirmacion TEXT,
  envio TEXT NOT NULL CHECK (envio IN ('por_enviar', 'enviado', 'retenido')),
  creada INTEGER NOT NULL,
  actualizada INTEGER NOT NULL,
  confirmada INTEGER
) STRICT, WITHOUT ROWID;

CREATE UNIQUE INDEX personas_correo ON personas (correo) WHERE confirmada IS NOT NULL;
CREATE INDEX personas_clave ON personas (clave);
CREATE INDEX personas_confirmacion ON personas (confirmacion) WHERE confirmacion IS NOT NULL;
CREATE INDEX personas_zona ON personas (zona) WHERE confirmada IS NOT NULL;
CREATE INDEX personas_pendientes ON personas (creada) WHERE confirmada IS NULL;

CREATE TABLE avisos (
  persona_id TEXT NOT NULL REFERENCES personas (id) ON DELETE CASCADE,
  fecha TEXT NOT NULL,
  servicio TEXT NOT NULL,
  PRIMARY KEY (persona_id, fecha, servicio)
) STRICT, WITHOUT ROWID;

CREATE INDEX avisos_fecha ON avisos (fecha, persona_id);

CREATE TABLE bajas (
  clave TEXT NOT NULL PRIMARY KEY,
  persona_id TEXT NOT NULL REFERENCES personas (id) ON DELETE CASCADE
) STRICT, WITHOUT ROWID;

CREATE INDEX bajas_persona ON bajas (persona_id);

CREATE TABLE envios (
  persona_id TEXT NOT NULL REFERENCES personas (id) ON DELETE CASCADE,
  dia TEXT NOT NULL,
  servicios TEXT,
  lote TEXT,
  estado TEXT NOT NULL CHECK (estado IN ('pendiente', 'enviado', 'fallido')),
  PRIMARY KEY (persona_id, dia)
) STRICT, WITHOUT ROWID;

CREATE INDEX envios_pendientes ON envios (lote) WHERE estado = 'pendiente';

CREATE TABLE limites (
  huella TEXT NOT NULL PRIMARY KEY,
  cuenta INTEGER NOT NULL,
  vence INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE consumo (
  dia TEXT NOT NULL PRIMARY KEY,
  enviados INTEGER NOT NULL
) STRICT, WITHOUT ROWID;
