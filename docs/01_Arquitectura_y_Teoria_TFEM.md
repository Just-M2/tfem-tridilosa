# TFEM — Documentación Técnica y Arquitectura del Sistema
**Software Dedicado para el Cálculo, Diseño y Análisis Estructural de TRIDILOSA**

---

## 1. Visión y Propósito del Proyecto

**TFEM (Tridilosa Finite Element & Matrix Analyzer)** es un entorno de ingeniería asistida por computadora (CAE) dedicado especial y exclusivamente al modelado paramétrico, análisis estructural, diseño normativo y cuantificación de **Tridilosas** —el sistema estructural tridimensional mixto de acero y concreto inventado en 1966 por el Ing. Heberto Castillo Martínez—.

### 1.1 Objetivos Fundamentales
1. **Especialización en Tridilosa:** A diferencia de programas generales (ETABS, SAP2000, CYPE 3D) donde modelar una estereoestructura mixta requiere dibujar miles de barras manualmente y carece de criterios propios del sistema, **TFEM** comprende nativamente los componentes de una Tridilosa: **Tridicapiteles**, **Triditrabes**, **Tridilosas Tapa (Tableros)**, **Piñas (módulos piramidales)**, **Placas de Nudo** y **Capas/Dovelas de Concreto**.
2. **Interfaz Gráfica Ultraligera (Estilo Alámbrico / ETABS):** Representación visual tridimensional e interactiva basada estrictamente en **Nodos (puntos 3D)** y **Líneas (vectores 1D)** con código de colores por tipo de elemento, estado de esfuerzo (Tensión vs. Compresión) o índice de trabajo (ratio Demanda/Capacidad), garantizando fluidez a 60 FPS incluso con decenas de miles de elementos.
3. **Motor de Cálculo en Julia de Alto Rendimiento:** Todo el procesamiento matemático, ensamblaje de matrices dispersas (`SparseArrays`), solución de sistemas lineales hiperestáticos, diseño de perfiles y optimización se ejecuta en **Julia**, aprovechando su velocidad cercana a C/Fortran y su ecosistema numérico nativo.
4. **Doble Enfoque de Cálculo (Clásico + Moderno):**
   - **Método Matricial de la Rigidez Espacial (3D) / MEF:** Análisis exacto en Julia considerando grados de libertad traslacionales (armadura espacial 3D, 3 DOF/nodo) y/o rotacionales (marco espacial / cáscara híbrida, 6 DOF/nodo) con colaboración del concreto.
   - **Método Simplificado del Ing. Heberto Castillo (HCM):** Cálculo analítico rápido por franjas, analogía de viga/tablero y distribución por ramas y secantes geométricas, ideal para predimensionamiento inmediato y validación cruzada (tal como se documenta en el *Cuaderno Nueve* del Arq. Javier Castillo Juárez).

---

## 2. Fundamentos Teóricos y Estructurales de la Tridilosa

Esta sección sintetiza la teoría original del Ing. Heberto Castillo Martínez y los apuntes técnicos de trabajo del Arq. Javier Castillo Juárez (*TRIDILOSA, Mis apuntes de trabajo* (Arq. Javier Castillo Juárez)), complementada con la literatura de análisis matricial y normatividad vigente (AISC / NTC-RCDF).

### 2.1 Principio Mecánico de Racionalización de Materiales
En una losa maciza tradicional de concreto reforzado, el concreto debajo del eje neutro se agrieta por tracción y no aporta resistencia estructural, actuando únicamente como peso muerto (representando hasta un 66% de masa ineficiente). La **Tridilosa** suprime ese concreto agrietado y asigna a cada material su función mecánica más elemental (fuerzas axiales puras):

| Componente | Material Principal | Función Estructural Primaria | Observaciones Técnicas |
| :--- | :--- | :--- | :--- |
| **Lecho Superior (Capa de Compresión + Cuerda Sup.)** | Concreto ($f'_c \ge 200\text{–}250\text{ kg/cm}^2$) + Acero | Absorbe la **compresión** por momento flexionante positivo y distribuye cargas locales. | Trabaja como **dovela** integrada en cada módulo. El acero del cordón superior se diseña principalmente para resistir el peso propio y del colado antes del fraguado (y cambios de temperatura con malla electrosoldada `6x6-10/10`), o bien tensión si existe **inversión de momentos** (volados/apoyos continuos). |
| **Lecho Inferior (Cuerda Inf.)** | Acero estructural (Varilla $F_y=4200$, Ángulo, PTR o Tubo $F_y=2530\text{–}3515\text{ kg/cm}^2$) | Absorbe exclusivamente la **tensión** por momento flexionante positivo. | En caso de **inversión de momentos** (zonas de apoyo continuo, capiteles o volados) o para controlar **vibraciones/flechas** aumentando la inercia ($I$), puede incorporar una capa inferior de concreto. |
| **Diagonales Espaciales ("Piñas")** | Perfiles de Acero (Ángulos, PTR, Tubos) | Absorben el **esfuerzo cortante ($V$)** transformándolo en fuerzas axiales puras de **tensión y compresión** alternadas. | No están contenidas en planos verticales; forman pirámides de base cuadrada, rectangular o triangular. Su diseño a compresión está gobernado críticamente por el **pandeo ($KL/r$)**. |
| **Cuerdas Transversales y Atiesadores** | Perfiles de Acero | Absorben esfuerzos secundarios de **torsión**, cierran geométricamente las celdas y aseguran estabilidad lateral (como estribos en bordes). | Suelen requerir el perfil mínimo que cumpla por relación de esbeltez. |
| **Nodos (Placas de Unión)** | Placa de Acero A-36 | Conectan las diagonales con los cordones longitudinales y transversales, transmitiendo el diferencial de cortante y tensión. | Su espesor nunca debe ser menor al espesor de ninguno de los elementos que concurren a ella. |

### 2.2 Macro-Componentes del Sistema en Edificaciones y Puentes
1. **Tridicapiteles:** Zona sobre las columnas donde se concentran los mayores esfuerzos cortantes (punzonamiento) y momentos negativos. Pueden llevar diagonales reforzadas, doble capa de concreto (superior e inferior) o macizarse completamente con concreto.
2. **Triditrabes:** Trabes anchas tridimensionales que van de capitel a capitel formando marcos reticulares con las columnas. Reciben las cargas de los tableros y suelen configurarse en geometrías **W**, **X** o **XX** (con posible concreto inferior para maximizar el momento de inercia y evitar oscilaciones).
3. **Tridilosa Tapa (Tablero):** Losa ligera apoyada perimetralmente sobre cuatro Triditrabes (o en un sentido). Configurada usualmente en **V** con concreto únicamente en la capa superior. Cuando se diseña con articulaciones tipo **Viga Gerber**, transmite únicamente cargas puntuales a las Triditrabes sin inducirles torsión ni momentos parásitos.
4. **Riostras Espaciales:** Piñas alternadas que ligan trabes principales en puentes o naves industriales para evitar el *"efecto de tecla de piano"*.

---

### 2.3 Tipologías Geométricas y Reglas de Modulación (Cuaderno Tres y Cinco)

#### Tipologías de Sección Transversal y Lechos
* **Tridilosa en V (Hacia abajo o hacia arriba):** 1 cordón inferior por cada 2 cordones superiores (o viceversa). Ideal para tableros tapa.
* **Tridilosa en W:** 2 ramas longitudinales inferiores y 3 ramas longitudinales superiores; 8 diagonales por módulo (4 a tensión y 4 a compresión). Permite colocar concreto inferior.
* **Tridilosa en X (1, 2, 3 o más lechos):** Nodos intermedios ("piñas" superpuestas). Al duplicar el número de lechos para un mismo peralte $H$:
  - La altura de cada sub-módulo se reduce a $H / N_{\text{lechos}}$.
  - El número de diagonales se duplica, dividiendo el cortante por barra a la mitad ($V/2$).
  - La longitud de pandeo de las diagonales disminuye a la mitad, incrementando drásticamente su capacidad a compresión y duplicando o cuadruplicando el momento de inercia compuesto.
* **Tridilosa en XX / Múltiple:** Para grandes claros, puentes vehiculares/ferrocarrileros o trabes maestras.

#### Reglas de Dimensionamiento y Restricciones Geométricas (Validaciones Automáticas del Software)
El motor de reglas de **TFEM** verificará automáticamente los siguientes criterios empíricos y teóricos establecidos por Heberto y Javier Castillo:
1. **Peralte ($H$ o $P$):**
   - Recomendado por eficiencia y control de flecha/vibración:
     $$H \in \left[\frac{L}{12},\, \frac{L}{10}\right]$$
   - Rango admisible extendido (sujeto a revisión de flecha y acero): desde $L/8$ hasta un límite mínimo absoluto de $L/20$.
   - *Restricción jerárquica:* El peralte del tablero ($H_{\text{tablero}}$) nunca debe ser mayor que el peralte de las Triditrabes ($H_{\text{trabe}}$) ni de los Tridicapiteles ($H_{\text{capitel}}$).
2. **Proporción Óptima del Módulo Ortogonal (Barras Iguales):**
   - Para que las diagonales tengan exactamente la misma longitud teórica que el largo ($LM$) y ancho ($AM$) del módulo ($LM = AM = L_d$), facilitando la fabricación en serie:
     $$LM = \sqrt{2} \cdot H \approx 1.4142 \cdot H \quad \Longleftrightarrow \quad H = \frac{\sqrt{2}}{2} \cdot LM \approx 0.7071 \cdot LM$$
3. **Relación Largo / Ancho del Módulo ($LM / AM$):**
   - En tableros:
     $$1.0 \le \frac{LM}{AM} \le 2.5$$
   - En Triditrabes: el módulo nunca debe ser más ancho que largo ($AM \le LM$).
4. **Secante Geométrica ($\sec\theta = L_d / H$):**
   - La longitud teórica de la diagonal en un módulo ortogonal de dimensiones $(LM, AM, H)$ es:
     $$L_d = \sqrt{\left(\frac{LM}{2}\right)^2 + \left(\frac{AM}{2}\right)^2 + H^2}$$
   - Se define la **secante de la diagonal** como la relación entre la longitud de la barra diagonal y el peralte:
     $$\sec\theta = \frac{L_d}{H}$$
   - **Criterio de eficiencia:** Se debe cumplir estrictamente que:
     $$\sec\theta = \frac{L_d}{H} \le 1.5$$
     *(Si $L_d > 1.5 H$, la diagonal queda demasiado acostada, perdiendo eficiencia ante el cortante).*
5. **Espesor Mínimo de la Losa de Concreto ($t_c$):**
   - Edificaciones (entrepisos y cubiertas): $t_c \ge 5\text{ cm}$ (comúnmente $5\text{ a }7.5\text{ cm}$; hasta $3\text{ cm}$ sólo en cubiertas ligeras no transitables).
   - Puentes peatonales: $t_c \ge 10\text{ cm}$.
   - Puentes vehiculares y ferroviarios: $t_c \in [15\text{ cm},\, 35\text{ cm}]$.
6. **Límites de Deflexión Vertical (Flecha Permisible $\Delta_{\max}$ - NTC RCDF):**
   - Elementos que no soportan muros ni elementos frágiles (incluyendo efectos a largo plazo):
     $$\Delta_{\max} \le \frac{L}{240} + 0.5\text{ cm}$$
   - Elementos cuyos desplazamientos afecten a elementos no estructurales (muros de mampostería):
     $$\Delta_{\max} \le \frac{L}{480} + 0.3\text{ cm}$$
   - *(En voladizos, los límites anteriores se duplican).*

---

## 3. Formulaciones Matemáticas para el Motor en Julia

El backend en **Julia** implementará dos motores de análisis complementarios y un módulo de diseño y detallado.

### 3.1 Motor A: Método Simplificado del Ing. Heberto Castillo (HCM)
Permite diseñar y predimensionar en milisegundos cualquier Triditrabe o Tablero equiparándolo a una viga o losa bajo ecuaciones clásicas de equilibrio:

1. **Esfuerzos en Diagonales por Cortante ($V_x$):**
   Dado el cortante $V(x)$ en la sección o coordenada nodal $x$, el esfuerzo axial por pieza diagonal ($V_P$) se obtiene dividiendo el cortante entre el número de diagonales que concurren a tomar dicho cortante en la sección ($n_d$, p. ej. $n_d=2$ en V simple, $n_d=4$ en W) y multiplicando por la secante:
   $$V_P(x) = \frac{V(x)}{n_d} \cdot \sec\theta = \frac{V(x)}{n_d} \cdot \frac{L_d}{H}$$
   - La mitad de las diagonales del módulo trabajan a **compresión** ($P_c = V_P$) y la otra mitad a **tensión** ($P_t = V_P$), invirtiéndose el signo al cruzar el centro del claro o puntos de inflexión.

2. **Esfuerzos en Cordones Longitudinales por Momento ($M_x$):**
   Dado el momento flexionante $M(x)$ en la coordenada $x$, el par interno horizontal total es:
   $$F(x) = \frac{M(x)}{H}$$
   - **En el Cordón Inferior (Tensión en momento positivo):**
     Si existen $n_{\text{ramas, inf}}$ ramas longitudinales inferiores:
     $$F_{R,\text{inf}}(x) = \frac{F(x)}{n_{\text{ramas, inf}}} = \frac{M(x)}{H \cdot n_{\text{ramas, inf}}}$$
   - **En el Cordón Superior (Compresión en momento positivo):**
     Las ramas centrales reciben el doble de carga tributaria que las ramas laterales de borde (a las cuales llegan sólo la mitad de diagonales).Para una trabe con $N_M$ módulos de ancho, el número de ramas centrales es $N_M - 1$ y existen $2$ ramas laterales:
     $$F_{\text{central}}(x) = \frac{F(x)}{N_M}, \qquad F_{\text{lateral}}(x) = \frac{F(x)}{2 N_M}$$
     *(Si existe losa de concreto integrada y no hay inversión de momentos, la compresión la toma el concreto; si trabaja como tridimensional pura sin concreto o durante el colado sin puntales, el acero superior se diseña a compresión con $F_R$).*

3. **Distribución en Tableros Perimetralmente Apoyados (Regla del Lado Corto y Triángulos Imaginarios):**
   - En tableros rectangulares apoyados perimetralmente (con relación $L_{\text{largo}} / L_{\text{corto}} \le 2$), el cálculo se rige por el **lado más corto ($L_C$)**.
   - El armado calculado para el sentido corto se repite perpendicularmente en el sentido largo desde los bordes hasta interceptar las diagonales a $45^\circ$ (punta del triángulo imaginario de distribución tributaria).

---

### 3.2 Motor B: Método Matricial de la Rigidez 3D y Elementos Finitos (MEF) en Julia

Para el análisis exacto de cualquier geometría arbitraria (incluyendo apoyos en 4 esquinas, claros asimétricos, aberturas, domos, sismo estático/dinámico y continuidad entre Tridicapiteles, Triditrabes y Tableros), **Julia** resolverá el sistema matricial global:

$$[K]_{\text{global}} \{D\} = \{P\}$$

#### 1. Elemento Barra Espacial 3D (Truss Element — 3 DOF por Nodo: $u_x, u_y, u_z$)
Aplicado a las diagonales, cordones inferiores y superiores cuando se modelan articulados en los nudos.
Para una barra $e$ que conecta el nodo $i(x_i, y_i, z_i)$ con el nodo $j(x_j, y_j, z_j)$:
- Longitud y cosenos directores:
  $$L = \sqrt{(x_j-x_i)^2 + (y_j-y_i)^2 + (z_j-z_i)^2}, \quad c_x = \frac{x_j-x_i}{L}, \quad c_y = \frac{y_j-y_i}{L}, \quad c_z = \frac{z_j-z_i}{L}$$
- Matriz de rigidez local $k_{\text{local}} = \frac{EA}{L} \begin{bmatrix} 1 & -1 \\ -1 & 1 \end{bmatrix}$ y matriz de transformación $T \in \mathbb{R}^{2 \times 6}$:
  $$T = \begin{bmatrix} c_x & c_y & c_z & 0 & 0 & 0 \\ 0 & 0 & 0 & c_x & c_y & c_z \end{bmatrix}$$
- Matriz de rigidez global del elemento ($6 \times 6$):
  $$K^{(e)} = T^T k_{\text{local}} T = \frac{EA}{L} \begin{bmatrix} G & -G \\ -G & G \end{bmatrix}, \quad \text{donde } G = \begin{bmatrix} c_x^2 & c_x c_y & c_x c_z \\ c_y c_x & c_y^2 & c_y c_z \\ c_z c_x & c_z c_y & c_z^2 \end{bmatrix}$$
- Fuerza axial interna una vez obtenidos los desplazamientos globales $\{v^{(e)}\}$:
  $$u^{(e)} = T v^{(e)}, \qquad N^{(e)} = \frac{EA}{L} (u_2 - u_1)$$
  *(Convención: $N^{(e)} > 0$ Tensión, $N^{(e)} < 0$ Compresión).*

#### 2. Elemento Pórtico Espacial 3D (Frame Element — 6 DOF por Nodo) y Modelado de la Losa de Concreto
Para capturar la continuidad de cuerdas corridas, columnas, excentricidades o el efecto de la capa de concreto sin saturar la interfaz gráfica:
- **Opción 1 (Modelo Reticular Equivalente / Biela-Tirante en Línea-Nodo):** La dovela de concreto de cada módulo cuadrado/rectangular se modela mediante barras equivalentes en el plano superior (longitudinales, transversales y diagonales de membrana en el lecho superior) cuya área efectiva $A_{\text{eq}}$ y módulo de elasticidad $E_c = 14,000\sqrt{f'_c}$ (o $8,000\sqrt{f'_c}$ según concreto) representan la rigidez axial y en cortante en el plano de la losa de espesor $t_c$. Esto mantiene el modelo **100% basado en líneas y nodos** y ultraligero.
- **Opción 2 (Elemento Shell / Membrana Plana de 4 Nodos Opcional en Solver):** En caso de requerir esfuerzos locales de flexión en la dovela de concreto, el solver en Julia puede ensamblar elementos finitos de membrana/placa de 4 nodos conectados a los nodos superiores, mientras la GUI solo dibuja el contorno alámbrico del panel.

---

### 3.3 Diseño de Secciones, Pandeo, Concreto y Placas de Nudo (Cuaderno Cinco y Seis)

#### 1. Diseño de Elementos de Acero a Tensión (ASD / AISC)
- Esfuerzo permisible a tracción ($\Omega_t = 1.67$):
  $$F_t = 0.60 F_y \quad (\text{p. ej. } F_t = 1,518\text{ kg/cm}^2 \text{ para A-36 con } F_y = 2,530\text{ kg/cm}^2)$$
- Área requerida y capacidad:
  $$A_{s,\text{req}} = \frac{P_t}{0.60 F_y}, \qquad R_t = 0.60 F_y A_g$$
- Límite de esbeltez a tensión (RCDF): $KL/r \le 240$ para miembros principales ($300$ en secundarios; varillas redondas a tensión no tienen límite de esbeltez).

#### 2. Diseño de Elementos de Acero a Compresión y Pandeo (Euler / AISC ASD)
- Relación de esbeltez efectiva: $\lambda = \frac{KL}{r_{\min}}$, donde $r_{\min} = \sqrt{\frac{I_{\min}}{A}}$ y $K = 1.0$ para diagonales articuladas en armaduras espaciales.
- Límite de esbeltez máxima a compresión:
  $$\frac{KL}{r} \le 200 \quad (\text{recomendado } \le 120 \text{ para evitar efectos de 2º orden y vibración})$$
  *(Si $KL/r > 200$, la capacidad a compresión se asigna automáticamente como $0.00\text{ kg}$, tal como en las tablas del manual).*
- Relación de esbeltez límite elástica/inelástica ($C_c$):
  $$C_c = \sqrt{\frac{2\pi^2 E}{F_y}}$$
  *(Con $E = 2,039,000\text{ kg/cm}^2$: $C_c = 126.1$ para $F_y = 2,530\text{ kg/cm}^2$; $C_c = 107.0$ para $F_y = 3,515\text{ kg/cm}^2$).*
- **Columnas Cortas e Intermedias ($\frac{KL}{r} < C_c$ — Pandeo Inelástico AISC):**
  $$F_a = \frac{\left[1 - \frac{(KL/r)^2}{2 C_c^2}\right] F_y}{\frac{5}{3} + \frac{3(KL/r)}{8 C_c} - \frac{(KL/r)^3}{8 C_c^3}}$$
- **Columnas Largas ($\frac{KL}{r} \ge C_c$ — Pandeo Elástico de Euler AISC):**
  $$F_a = \frac{12\pi^2 E}{23 (KL/r)^2}$$
- **embros Secundarios con $L/r > 120$:**
  $$F_{as} = \frac{F_a}{1.6 - \frac{L}{200 r}}$$
- **Capacidad admisible a compresión:**
  $$R_c = F_a \cdot A_g$$

#### 3. Capacidad de la Dovela de Concreto y Momento de Inercia Compuesto (Teorema de Steiner)
- **Capacidad a compresión de la losa:**
  $$P_{u,\text{concreto}} = 0.85 f'_c (A_g - A_{st}) + F_y A_{st}$$
- **Momento de Inercia de la Sección Compuesta ($I_x, I_y$):**
  Para verificar deflexiones y rigidez relativa Triditrabe vs. Columna, el programa transforma el área de acero a concreto equivalente mediante la relación modular $n = E_s / E_c$, calcula el centroide de la sección compuesta (concreto superior + concreto inferior opcional + cuerdas de acero) y aplica el Teorema de Ejes Paralelos de Steiner:
  $$I_{\text{total}} = \sum \left( I_{0,i} + A_i d_i^2 \right)$$

#### 4. Diseño y Geometría de Placas de Unión en Nodos y Longitud Real de Corte de Barras
Uno de los aportes prácticos más valiosos del manual (Cuaderno Cinco, págs. 91–105) es el cálculo exacto del **descuento geométrico de las barras diagonales** y el **dimensionamiento de la placa de nudo**:
- **Espesor y resistencia al corte de la placa ($V_r$):**
  - El espesor de la placa $t_{\text{placa}}$ nunca será menor al espesor máximo de las barras concurrentes ($\max(t_i)$).
  - La placa se revisa ante la diferencia de fuerzas axiales/cortantes concurrentes al nudo ($\Delta F$) mediante la capacidad al corte:
    $$V_r = 0.60 F_y A_w$$
- **Traza de Soldadura y Longitud Real de Corte ($L_{\text{real}}$):**
  Dado que la diagonal tiene un ancho o diámetro finito $h_2$ (diagonal exterior si es PTR/Ángulo, o diámetro si es Tubo), al inclinarse e intersectar la placa de nudo su longitud real de corte es menor que la longitud teórica a ejes $d = \sqrt{\text{AM}_t^2 + h^2}$:
  1. Ángulo teórico respecto a la vertical:
     $$\alpha = \arctan\left(\frac{\text{AM}_t}{h}\right)$$
  2. Corrección angular $\beta$ por el espesor/sección del perfil $h_2$:
     $$d_2 = \sqrt{d^2 - h_2^2}, \qquad \beta = \arctan\left(\frac{h_2}{d_2}\right)$$
  3. Secante real corregida:
     $$\text{sec}_{\text{real}} = \sec(\alpha - \beta)$$
  4. **Traza horizontal sobre la placa** (para dimensionar el tamaño de la placa más $1.5\times$ el diámetro del electrodo, mín. $1/8"$ en losas y $3/16"$ en puentes):
     $$\text{Traza} = h_2 \cdot \text{sec}_{\text{real}}$$
  5. **Longitud real de corte del perfil diagonal:**
     $$L_{\text{barra, real}} = h \cdot \text{sec}_{\text{real}}$$

---

## 4. Arquitectura del Software (Motor Gráfico en Rust + Motor de Cálculo en Julia)

Para lograr un rendimiento extremo tanto en el renderizado 3D de decenas de miles de líneas y nodos como en el análisis numérico matricial, **TFEM** utiliza una arquitectura híbrida de dos lenguajes de alto rendimiento:
- **Frontend / Motor Gráfico en RUST (`tfem_gui`):** Aplicación nativa de escritorio compilada en Rust (usando `eframe` / `egui` con renderizado acelerado para el visor CAD 3D de Líneas y Nodos estilo ETABS). Garantiza consumo mínimo de memoria RAM, arranque instantáneo, 60+ FPS constantes y paneles de ingeniería de alta densidad.
- **Backend / Motor Matemático en JULIA (`julia_engine`):** Ejecuta el generador topológico, el ensamblaje de matrices dispersas (`SparseArrays`), la resolución del Método Matricial de la Rigidez 3D, el Método Simplificado de Heberto Castillo (HCM), el diseño AISC/RCDF y la cuantificación.

```mermaid
flowchart LR
    subgraph Frontend["Motor Gráfico Nativo en RUST (egui / eframe 3D)"]
        UI["Paneles de Ingeniería CAD\n(Parámetros: Claro, Peralte, V/W/X/2X)"]
        Viewport["Visor 3D de Líneas y Nodos (Estilo ETABS)\n(Cámara Orbital, Capas, Semáforo D/C, Deformada)"]
        Tables["Tablas de Resultados, Planos de Taller\ny Cuantificación (BOM)"]
    end

    subgraph IPC["Puente de Datos JSON de Baja Latencia"]
        Bridge["Comunicación Proceso Rust <-> Julia"]
    end

    subgraph Backend["Motor Científico en JULIA (v1.13)"]
        Gen["Generador Paramétrico de Topología\n(Tridicapiteles, Triditrabes, Tableros)"]
        SolverFEM["Solver Matricial 3D (SparseArrays)\n[K]{D} = {P}"]
        SolverHCM["Solver Simplificado Heberto Castillo\n(Cortantes, Momentos, Secantes)"]
        Design["Módulo de Diseño AISC / RCDF\n(Pandeo KL/r, Placas, Cortes Reales)"]
        Catalog["Catálogo de Perfiles\n(Ángulos, PTR, Tubos, Varillas, Placas)"]
    end

    UI --> Bridge
    Bridge --> Gen
    Gen --> SolverFEM
    Gen --> SolverHCM
    Catalog --> Design
    SolverFEM --> Design
    SolverHCM --> Design
    Design --> Bridge
    Bridge --> Viewport
    Bridge --> Tables
```

### 4.1 Estructura del Motor en Julia (`TridilosaCore.jl`)
Dado que ya contamos con **Julia 1.13.0** instalado en el sistema, el núcleo en Julia se estructurará en módulos puros de alto rendimiento:
1. `GeometryGenerator.jl`: Recibe las dimensiones generales (claros $L_x, L_y$, peralte $H$, número de módulos, tipología `V`, `W`, `X`, `2X`, `3X`, zonas de Tridicapiteles y Triditrabes) y genera instantáneamente la malla espacial de `Node3D(id, x, y, z, layer, restraints)` y `BarElement(id, node_i, node_j, role, section_id)`.
2. `Catalogs.jl`: Base de datos integrada de perfiles comerciales (Ángulos de lados iguales $L$, PTR cuadrados y rectangulares, Tubos circulares cédula 30/40, Varillas corrugadas AR-42 y lisas A-36, Placas y Concretos $f'_c$) con sus propiedades ($A, I, r_{\min}, \text{peso/m}, h_2$).
3. `MatrixSolver.jl`: Ensamblaje disperso (`SparseMatrixCSC`) de la matriz de rigidez global 3D, aplicación de condiciones de frontera (apoyos perimetrales, 4 esquinas, vigas continuas, volados), cargas gravitacionales por área tributaria y sismo estático (RCDF), resolviendo $\{D\} = K \backslash P$ en milisegundos.
4. `CastilloMethod.jl`: Implementación fiel del Método Simplificado del Ing. Heberto Castillo para comparativa directa (% de diferencia HCM vs. Matriz de Rigidez, como en el Cuaderno Nueve).
5. `SteelConcreteDesign.jl`: Verificación y selección óptima automática de perfiles por tensión y pandeo a compresión ($C_c, F_a, F_{as}$), cálculo de momento de inercia compuesto por Steiner, revisión de flechas ($\Delta \le L/240 + 5\text{ mm}$), diseño de placas de unión y cálculo de longitudes reales de corte y trazas.
6. `Quantifier.jl`: Generador automático de la tabla de cuantificación (peso neto, peso con 10% de desperdicio, kg/m², kg/ml, conteo de diagonales, cuerdas, atiesadores verticales y placas, y presupuesto a Precios Unitarios).

### 4.2 Características del Visor 3D de Líneas y Nodos (Estilo ETABS)
- **Vistas Múltiples:** Planta ($XY$), Alzado Longitudinal ($XZ$), Alzado Transversal ($YZ$) y Vista Isométrica 3D interactiva (órbita, pan, zoom).
- **Sistema de Capas (Layers):** Activar/desactivar visibilidad de:
  - `Nodos` (Superiores, Intermedios, Inferiores, Apoyos).
  - `Cordón Superior Longitudinal y Transversal`.
  - `Cordón Inferior Longitudinal y Transversal`.
  - `Diagonales (Piñas)` y `Atiesadores Verticales`.
  - `Contorno Alámbrico de Dovelas de Concreto` (Losa superior / Losa inferior).
- **Modos de Coloración en Tiempo Real:**
  1. **Por Rol Estructural:** Azul (Cordón Sup.), Rojo/Naranja (Cordón Inf.), Gris/Cian (Diagonales), Amarillo (Atiesadores).
  2. **Por Naturaleza del Esfuerzo:** Rojo (Compresión), Verde/Azul (Tensión), Gris (Elemento nulo).
  3. **Semáforo de Diseño (Ratio Demanda / Capacidad):**
     - Verde ($D/C \le 0.90$ — Cumple holgadamente).
     - Amarillo ($0.90 < D/C \le 1.00$ — Al límite).
     - Rojo ($D/C > 1.00$ o $KL/r > 200$ — Falla por esfuerzo o pandeo, replicando el diagnóstico visual del Cuaderno Diez, págs. 187–191).
  4. **Por Perfil Asignado:** Código de colores según la sección comercial asignada tras el diseño automático (p. ej. `L 1"x1/8"`, `L 2"x3/16"`, `PTR 1"`, etc.) y deformada exagerada bajo carga.

---

## 5. Estructura de Directorios Propuesta para el Proyecto

```text
./tfem-tridilosa/
├── docs/                                  # Documentación técnica y manuales del proyecto
│   ├── 01_Arquitectura_y_Teoria_TFEM.md   # Documento maestro de ingeniería y arquitectura
│   ├── 02_Manual_Matematico_Tridilosa.md  # Ecuaciones detalladas (MEF 3D, Método HCM, Pandeo, Placas)
│   └── 03_Especificacion_GUI_y_Datos.md   # Formato JSON de modelos, capas y flujo de interfaz
├── julia_engine/                          # Motor de cálculo científico en Julia
│   ├── Project.toml                       # Dependencias de Julia (LinearAlgebra, SparseArrays, HTTP/JSON3)
│   └── src/
│       ├── TridilosaCore.jl               # Módulo principal del motor
│       ├── Catalogs.jl                    # Base de datos de perfiles (Ángulos, PTR, Tubos, Varillas)
│       ├── GeometryGenerator.jl           # Generador paramétrico de mallas V, W, X, 2X, Capiteles y Trabes
│       ├── MatrixSolver.jl                # Método Matricial de la Rigidez 3D (MEF líneas y nodos)
│       ├── CastilloMethod.jl              # Método Simplificado del Ing. Heberto Castillo
│       ├── DesignEngine.jl                # Diseño AISC/RCDF, Inercia Steiner, Placas y Cortes Reales
│       └── Quantifier.jl                  # Cuantificación de materiales, desperdicios y costos
├── gui/                                   # Interfaz gráfica interactiva de líneas y nodos (estilo ETABS)
└── tests/                                 # Casos de validación contra el Manual del Arq. Javier Castillo
    ├── test_cuaderno5_viga10m.jl          # Validación Tridilosa en V de 10m (10 y 11 módulos)
    ├── test_cuaderno9_w10m.jl             # Validación HCM vs Matriz de Rigidez (Tridilosa en W, 53 nudos, 160 barras)
    └── test_cuaderno10_6x6m.jl            # Validación Tablero 6x6m con peraltes de 30, 50, 60, 75 y 100 cm
```
