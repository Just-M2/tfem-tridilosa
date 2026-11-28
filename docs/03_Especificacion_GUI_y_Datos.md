# Especificación de la Interfaz Gráfica (GUI Líneas y Nodos) y Contrato de Datos con Julia

Este documento define la experiencia de usuario (UX/UI) para el modelador de **Tridilosas** basado en **Líneas y Nodos** (inspirado en la ligereza y claridad visual de **ETABS / SAP2000**), así como la estructura de datos JSON mediante la cual la interfaz gráfica se comunica en tiempo real con el motor de cálculo en **Julia**.

---

## 1. Filosofía del Modelador Basado en Líneas y Nodos (Estilo ETABS)

Una Tridilosa mediana o grande contiene fácilmente entre **200 y 5,000 barras** y cientos de nudos. Si se renderizaran sólidos 3D extruidos con biseles y soldaduras para cada barra, el programa se volvería pesado y lento. Por ello, **TFEM** adopta el paradigma profesional de ingeniería estructural:

1. **Nodos (Esferas/Puntos 3D ligeros):**
   - Cada nodo tiene un `id`, coordenadas `(x, y, z)`, una capa (`SUPERIOR`, `INTERMEDIO`, `INFERIOR`) y condiciones de apoyo (`UX, UY, UZ, RX, RY, RZ`).
   - Los nodos con apoyo (columnas, muros perimetrales o apoyos articulados/empotrados) muestran un símbolo geométrico ligero (triángulo/pirámide verde o magenta al estilo ETABS).
2. **Elementos Barra (Líneas Vectoriales 1D de Alto Rendimiento):**
   - Cada barra es un segmento lineal `Line(node_i, node_j)` clasificado por rol:
     - `cs`: Cordón Superior Longitudinal
     - `ts`: Cordón Superior Transversal
     - `ci`: Cordón Inferior Longitudinal
     - `ti`: Cordón Inferior Transversal
     - `d`: Diagonal Espacial ("Piña")
     - `v`: Atiesador Vertical (en sistemas X / 2X y bordes)
3. **Dovelas de Concreto ( Diafragmas / Contornos Semitransparentes ):**
   - Las capas de concreto superior (y/o inferior en Tridicapiteles y Triditrabes) se visualizan como un plano alámbrico o sombreado traslúcido muy ligero (`opacity: 0.15`) que puede encenderse o apagarse con un clic, sin ocultar las barras internas.

---

## 2. Distribución de la Interfaz Gráfica (Layout Principal)

```text
+--------------------------------------------------------------------------------------------------+
| [Logo TFEM]  Archivo | Generador Paramétrico | Análisis (Julia) | Diseño AISC/RCDF | Cuantificación |
+-----------------------+--------------------------------------------------+-----------------------+
| PANEL IZQUIERDO       |              VISOR 3D INTERACTIVO                | PANEL DERECHO         |
| Parámetros y Árbol    |           (Líneas y Nodos - Estilo ETABS)        | Inspector y Semáforo  |
|                       |                                                  |                       |
| 1. Geometría Global   |   [Vista: 3D | Planta XY | Alzado XZ | YZ]       | Nodo / Barra Selec.:  |
|  - Tipo: [V / W / X]  |   [Color: Rol | Tensión/Comp | Semáforo D/C]     |  - ID: Barra #42 (d)  |
|  - Claro Lx: [10.0 m] |                                                  |  - Longitud Teórica   |
|  - Claro Ly: [ 5.0 m] |         o---------o---------o---------o          |  - Longitud Corte Real|
|  - Peralte H:[ 0.70m] |          \       / \       / \       /           |  - Fuerza Axial (ton) |
|  - Módulos X:[ 10  ]  |           \  d  /   \  d  /   \  d  /            |  - Perfil Asignado    |
|  - Módulos Y:[  5  ]  |            \   /     \   /     \   /             |  - Esbeltez KL/r      |
|  - Lechos:   [  1  ]  |             o=========o=========o                |  - Ratio D/C: [0.78]  |
|                       |                                                  |                       |
| 2. Zonas Estructurales|                                                  | Validaciones HCM:     |
|  - Tridicapiteles     |                                                  |  [OK] Peralte L/14.2  |
|  - Triditrabes        |                                                  |  [OK] Secante = 1.42  |
|  - Tableros Tapa      |                                                  |  [OK] Flecha < L/240  |
+-----------------------+--------------------------------------------------+-----------------------+
| PANEL INFERIOR (Pestañas de Ingeniería):                                                         |
| [1. Comparativa HCM vs Matriz Rigidez] [2. Tabla de Capacidades] [3. Placas y Cortes] [4. BOM]   |
+--------------------------------------------------------------------------------------------------+
```

---

## 3. Flujo de Trabajo del Ingeniero / Arquitecto en TFEM

1. **Paso 1 — Creación o Asistente Paramétrico:**
   - El usuario elige entre modelar una **Triditrabe aislada**, un **Tablero de Tridilosa**, un **Puente Vehicular/Peatonal** o un **Sistema Completo de Edificio (Tridicapiteles + Triditrabes + Losa Tapa)**.
   - Al ingresar el claro $L_x$, el asistente sugiere automáticamente el peralte óptimo ($L/10$ a $L/12$) y la modulación ortogonal ($LM = 1.4142 H$) para lograr **barras de igual longitud**, mostrando en vivo si la secante cumple $\sec\theta \le 1.5$.
2. **Paso 2 — Asignación de Apoyos, Materiales y Cargas:**
   - Selección rápida de apoyos: *Apoyo Perimetral*, *4 Esquinas (Columnas)*, *Apoyo en Un Sentido (2 Extremos)*, *Con Volados (Inversión de Momentos)*, o selección libre de nodos en el visor 3D.
   - Cargas: Carga Muerta ($CM$), Carga Viva ($CV$), espesor de losa de concreto ($t_c$) y cálculo automático de peso propio.
3. **Paso 3 — Procesamiento Dual en Julia (`[Ejecutar Análisis en Julia]`):**
   - El motor en Julia resuelve simultáneamente:
     1. El **Método Matricial de la Rigidez 3D** ($[K]\{D\}=\{P\}$).
     2. El **Método Simplificado del Ing. Heberto Castillo (HCM)**.
4. **Paso 4 — Revisión Visual (Verde / Rojo) y Optimización de Perfiles:**
   - Al igual que en el *Cuaderno Diez* (págs. 187–191), el visor 3D pinta en **Verde** los elementos que cumplen y en **Rojo** los que fallan por esfuerzo o pandeo ($KL/r > 200$), permitiendo oprimir un botón `[Auto-Diseñar Perfiles Óptimos]` para que Julia asigne el perfil comercial más ligero (Ángulo, PTR o Varilla) que cumpla en cada módulo o zona.
5. **Paso 5 — Planos de Taller, Placas de Nudo y Cuantificación (BOM):**
   - Generación inmediata de:
     - Tabla de **Longitudes Reales de Corte** y **Trazas en Placas** (fórmulas de la secante corregida por diámetro/sección del perfil).
     - **Tabla de Cuantificación de Materiales** con peso neto, 10% de desperdicio, $\text{kg/m}^2$ y presupuesto estimado.

---

## 4. Contrato de Datos JSON (Frontend $\leftrightarrow$ Motor Julia)

### 4.1 Petición de Entrada hacia Julia (`ModelRequest.json`)
```json
{
  "project_name": "Tablero Tridilosa 10x5m - Cuaderno 10",
  "geometry": {
    "topology_type": "V",
    "span_x": 10.0,
    "span_y": 5.0,
    "depth_h": 0.70,
    "modules_x": 10,
    "modules_y": 5,
    "num_layers": 1,
    "cantilever_left_x": 0.0,
    "cantilever_right_x": 0.0
  },
  "supports": {
    "preset": "SIMPLY_SUPPORTED_ENDS_X",
    "custom_restrained_nodes": []
  },
  "materials_and_loads": {
    "steel_grade": "ASTM_A36",
    "fy_steel_kg_cm2": 2530.0,
    "rebar_fy_kg_cm2": 4200.0,
    "concrete_fc_kg_cm2": 250.0,
    "top_slab_thickness_cm": 5.0,
    "bottom_slab_thickness_cm": 0.0,
    "dead_load_kg_m2": 250.0,
    "live_load_kg_m2": 250.0,
    "include_self_weight": true
  },
  "design_options": {
    "preferred_family_diagonals": "ANGLE_EQUAL",
    "preferred_family_chords_top": "ANGLE_EQUAL",
    "preferred_family_chords_bottom": "ANGLE_EQUAL",
    "auto_select_profiles": true,
    "waste_percentage": 10.0
  }
}
```

### 4.2 Respuesta de Salida desde Julia (`AnalysisResult.json`)
```json
{
  "status": "SUCCESS",
  "solve_time_ms": 4.2,
  "geometric_checks": {
    "module_length_x": 1.0,
    "module_width_y": 1.0,
    "theoretical_diagonal_length": 0.994987,
    "secant_ratio": 1.4214,
    "secant_ok": true,
    "span_to_depth_ratio": 14.28,
    "max_deflection_mm": 10.93,
    "allowable_deflection_mm": 46.67,
    "deflection_ok": true
  },
  "nodes": [
    {"id": 1, "x": 0.0, "y": 0.0, "z": 0.70, "layer": "TOP", "is_support": true, "uz_mm": 0.0, "rz_ton": 1.25}
  ],
  "bars": [
    {
      "id": 1,
      "node_i": 1,
      "node_j": 122,
      "role": "d",
      "module_x": 1,
      "module_y": 1,
      "length_theoretical_cm": 99.50,
      "length_real_cut_cm": 95.82,
      "plate_trace_cm": 6.84,
      "axial_force_fem_ton": -3.55,
      "axial_force_hcm_ton": -3.571,
      "state": "COMPRESSION",
      "assigned_profile": "2\" x 3/16\"",
      "capacity_ton": 4.287,
      "slenderness_kl_r": 97.55,
      "dc_ratio": 0.828,
      "passes": true
    }
  ],
  "quantification": {
    "total_bars_without_plates": 600,
    "total_plates": 221,
    "net_weight_kg": 997.96,
    "gross_weight_with_waste_kg": 1097.75,
    "steel_consumption_kg_m2": 19.96,
    "concrete_volume_m3": 2.50
  }
}
```
