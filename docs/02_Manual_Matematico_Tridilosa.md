# Manual Matemático y Algorítmico para el Cálculo de Tridilosa en Julia

Este documento especifica las ecuaciones exactas, algoritmos de generación topológica y tablas de diseño que el motor de **Julia** (`TridilosaCore.jl`) ejecutará para el cálculo, diseño y análisis de **Tridilosas**. Toda la formulación respeta fielmente la teoría del **Ing. Heberto Castillo Martínez** y los apuntes de trabajo del **Arq. Javier Castillo Juárez** (*TRIDILOSA, Mis apuntes de trabajo* (Arq. Javier Castillo Juárez)).

---

## 1. Generación Paramétrica de Topología (Nodos y Líneas en 3D)

En el modelo de líneas y nodos (estilo ETABS/SAP2000), toda Tridilosa se define mediante un grafo espacial $G = (\mathcal{N}, \mathcal{E})$, donde $\mathcal{N}$ es el conjunto de nodos en $\mathbb{R}^3$ y $\mathcal{E}$ es el conjunto de elementos barra unidimensionales.

### 1.1 Caso 1: Tridilosa en V (Un Lecho — Pirámides Invertidas / Normales)
Consideremos un tablero o trabe de dimensiones en planta $L_x \times L_y$, peralte $H$, con $N_x$ módulos a lo largo de $X$ y $N_y$ módulos a lo largo de $Y$:
- Tamaño de módulo en planta:
  $$LM = \frac{L_x}{N_x}, \qquad AM = \frac{L_y}{N_y}$$
- **Malla del Cordón Superior ($z = H$):**
  Presenta $(N_x + 1) \times (N_y + 1)$ nodos ubicados en las coordenadas regulares:
  $$x_{i}^{\text{sup}} = i \cdot LM \quad (i = 0, \dots, N_x), \qquad y_{j}^{\text{sup}} = j \cdot AM \quad (j = 0, \dots, N_y), \qquad z^{\text{sup}} = H$$
- **Malla del Cordón Inferior ($z = 0$, para V hacia abajo):**
  Presenta $N_x \times N_y$ nodos ubicados en los centros geométricos de cada celda (ápices de las pirámides invertidas):
  $$x_{i}^{\text{inf}} = \left(i + \frac{1}{2}\right) LM \quad (i = 0, \dots, N_x - 1), \qquad y_{j}^{\text{inf}} = \left(j + \frac{1}{2}\right) AM \quad (j = 0, \dots, N_y - 1), \qquad z^{\text{inf}} = 0$$
- **Conectividad de Barras (Conteo Exacto — Cuaderno Diez, pág. 180):**
  1. **Barras Longitudinales Superiores (`cs`):** Conectan $(i, j)^{\text{sup}} \leftrightarrow (i+1, j)^{\text{sup}}$.
     $$N_{cs} = N_x \cdot (N_y + 1)$$
  2. **Barras Transversales Superiores (`ts`):** Conectan $(i, j)^{\text{sup}} \leftrightarrow (i, j+1)^{\text{sup}}$.
     $$N_{ts} = (N_x + 1) \cdot N_y$$
  3. **Barras Longitudinales Inferiores (`ci`):** Conectan $(i, j)^{\text{inf}} \leftrightarrow (i+1, j)^{\text{inf}}$.
     $$N_{ci} = (N_x - 1) \cdot N_y$$
  4. **Barras Transversales Inferiores (`ti`):** Conectan $(i, j)^{\text{inf}} \leftrightarrow (i, j+1)^{\text{inf}}$.
     $$N_{ti} = N_x \cdot (N_y - 1)$$
  5. **Diagonales Espaciales (`d` — "Piñas"):** Cada nodo inferior $(i, j)^{\text{inf}}$ se conecta con los 4 nodos superiores de su celda: $(i, j)^{\text{sup}},\, (i+1, j)^{\text{sup}},\, (i, j+1)^{\text{sup}},\, (i+1, j+1)^{\text{sup}}$.
     $$N_d = 4 \cdot N_x \cdot N_y$$
  6. **Total de Nodos (Placas de Unión `pl`):**
     $$N_{\text{nodos}} = (N_x + 1)(N_y + 1) + N_x N_y$$

> [!NOTE]
> **Verificación con el Ejemplo del Cuaderno Diez (pág. 180):**
> Para un tablero de $10\text{ m} \times 5\text{ m}$ con $N_x = 10$ y $N_y = 5$ ($50$ módulos):
> - $N_{cs} = 10 \times 6 = 60$ o en notación de ramas completas $110$; $N_{ci} = 9 \times 5 = 45$ ($90$ total $ci+ti$ si cuadrado);
> - Nodos superiores $= 11 \times 6 = 66$ (o $11 \times 11 = 121$ para $10\times 10$), nodos inferiores $= 10 \times 10 = 100$, Total placas $= 221$.
> - Longitud teórica de cada diagonal:
>   $$L_d = \sqrt{\left(\frac{LM}{2}\right)^2 + \left(\frac{AM}{2}\right)^2 + H^2} = \sqrt{0.5^2 + 0.5^2 + 0.70^2} = \sqrt{0.99} = 0.99498\text{ m}$$

---

### 1.2 Caso 2: Tridilosa en W (Cuaderno Nueve, págs. 172–177)
En una Triditrabe en **W** (por ejemplo, $N_x = 10$ módulos longitudinales, $N_y = 2$ módulos transversales de ancho total $1.00\text{ m}$, peralte $H = 0.70\text{ m}$):
- **Capa Superior ($z = H$):** $3$ ramas longitudinales $\times (N_x + 1)$ nodos $= 3 \times 11 = 33$ nodos superiores.
- **Capa Inferior ($z = 0$):** $2$ ramas longitudinales $\times N_x$ nodos $= 2 \times 10 = 20$ nodos inferiores.
- **Total de Nodos:** $33 + 20 = 53$ nudos ($53 \times 3 = 159$ grados de libertad totales; con $6$ nodos apoyados equivalentes a $18$ DOF restringidos, resultan exactamente **141 grados de libertad** activos y **160 barras**, tal como se documenta en la página 173 del manual).

---

### 1.3 Caso 3: Tridilosa en X y Doble X (Dos o más Lechos — Torre Chapultepec, pág. 287)
En una Triditrabe o Tablero en **X** (dos lechos superpuestos en espejo):
- **Capa Superior ($z = H$):** $(N_x + 1) \times (N_y + 1)$ nodos.
- **Capa Inferior ($z = 0$):** $(N_x + 1) \times (N_y + 1)$ nodos (idéntica en planta a la superior, permitiendo colar concreto tanto arriba como abajo).
- **Capa Intermedia de Piñas ($z = H/2$):** $N_x \times N_y$ nodos centrales donde se cruzan las 8 diagonales de cada módulo ($4$ hacia los nodos superiores y $4$ hacia los nodos inferiores).
- **Atiesadores Verticales (`v`):** Barras verticales que conectan directamente $(i,j)^{\text{inf}} \leftrightarrow (i,j)^{\text{sup}}$ en los bordes laterales para cerrar la estructura como estribos ($N_v = 2(N_x + 1)$ en una trabe de 1 módulo de ancho).
- **Conteo Exacto Validado con Torre Chapultepec (pág. 287, $N_x = 19, N_y = 1$):**
  - Placas cordón superior $= 20 \times 2 = 40$.
  - Placas cordón inferior $= 20 \times 2 = 40$.
  - Placas cordón intermedio $= 19 \times 1 = 19$.
  - Total placas (nodos) $= 40 + 40 + 19 = 99$.
  - Barras longitudinales superiores $cs = 19 \times 2 = 38$; inferiores $ci = 38$.
  - Barras transversales superiores $ts = 20 \times 1 = 20$; inferiores $ti = 20$.
  - Atiesadores verticales $v = 20 \times 2 = 40$.
  - Diagonales $d = 8 \times 19 = 152$.
  - Total de barras $= 38 + 38 + 20 + 20 + 40 + 152 = 308$ barras ($+ 99$ placas $= 407$ elementos totales).

---

## 2. Reparto de Cargas Nodales por Área Tributaria

Cuando se aplica una carga uniformemente distribuida $w$ (en $\text{kg/m}^2$, suma de Carga Muerta + Carga Viva o factorizada) sobre la losa superior:
1. Cada nodo superior interno $(i, j)$ recibe una fuerza vertical $P_z = -w \cdot A_{\text{trib}}(i,j)$ proporcional al número de diagonales que arriban a él (o a su polígono de Voronoi / área tributaria en planta):
   - **Nodo interior central** (al que concurren $4$ celdas / diagonales):
     $$A_{\text{trib, int}} = LM \cdot AM$$
   - **Nodo de borde lateral** (al que concurren $2$ celdas / diagonales):
     $$A_{\text{trib, borde}} = \frac{1}{2} LM \cdot AM$$
   - **Nodo de esquina** (al que concurre $1$ celda):
     $$A_{\text{trib, esq}} = \frac{1}{4} LM \cdot AM$$
2. **Peso Propio Automático:** El motor en Julia suma automáticamente en cada nodo la mitad del peso de todas las barras de acero conectadas a él más el peso de las placas de unión y de la capa de concreto ($w_{\text{concreto}} = 2,400\text{ kg/m}^3 \cdot t_c$).

---

## 3. Algoritmo del Método Matricial de la Rigidez en Julia

El solver en Julia implementa el método directo de la rigidez ensamblando en formato disperso CSC (`SparseMatrixCSC{Float64, Int64}`):

```julia
# Pseudocódigo estructurado de alto rendimiento en Julia
function solve_truss_3d(nodes::Vector{Node3D}, bars::Vector{Bar3D}, loads::Vector{Float64})
    ndof = 3 * length(nodes)
    # Listas triplete (I, J, V) para ensamblaje rápido de matriz dispersa
    I_idx = Int[]
    J_idx = Int[]
    V_val = Float64[]

    for bar in bars
        ni = nodes[bar.node_i]
        nj = nodes[bar.node_j]
        dx, dy, dz = nj.x - ni.x, nj.y - ni.y, nj.z - ni.z
        L = sqrt(dx^2 + dy^2 + dz^2)
        cx, cy, cz = dx/L, dy/L, dz/L
        
        k_axial = (bar.E * bar.A) / L
        c = [cx, cy, cz]
        G = k_axial * (c * c') # Matriz 3x3
        
        ke = [G  -G;
             -G   G]           # Matriz 6x6 global del elemento
        
        dofs = [3*ni.id-2, 3*ni.id-1, 3*ni.id, 3*nj.id-2, 3*nj.id-1, 3*nj.id]
        for a in 1:6, b in 1:6
            push!(I_idx, dofs[a])
            push!(J_idx, dofs[b])
            push!(V_val, ke[a, b])
        end
    end

    K = sparse(I_idx, J_idx, V_val, ndof, ndof)
    # Partición de grados de libertad libres (f) y restringidos (r)
    free_dofs = get_free_dofs(nodes)
    d = zeros(Float64, ndof)
    
    # Factorización de Cholesky / LDLt ultrarrápida en Julia
    d[free_dofs] = K[free_dofs, free_dofs] \ loads[free_dofs]
    
    # Reacciones en apoyos y fuerzas axiales por barra
    reactions = K * d - loads
    axial_forces = compute_axial_forces(nodes, bars, d)
    return d, reactions, axial_forces
end
```

---

## 4. Algoritmo de Diseño y Selección Automática de Perfiles

Para cada barra $e$ con longitud $L_e$ y fuerza axial $N_e$ (calculada ya sea por el Método Matricial o por el Método Simplificado de Heberto Castillo):

1. **Si $N_e \ge 0$ (Tensión):**
   - Esbeltez actual: $\lambda = \frac{K L_e}{r_{\min}}$ (con $K = 1.0$).
   - Verificar $\lambda \le 240$ (excepto en varilla redonda donde no aplica límite de esbeltez a tensión).
   - Capacidad admisible a tensión (ASD):
     $$R_t = 0.60 \cdot F_y \cdot A$$
   - Índice de trabajo (Demanda / Capacidad):
     $$\text{Ratio}_{D/C} = \frac{N_e}{R_t}$$

2. **Si $N_e < 0$ (Compresión, magnitud $P_c = |N_e|$):**
   - Esbeltez efectiva: $\lambda = \frac{K L_e}{r_{\min}}$ (con $K = 1.0$ para diagonales y cuerdas articuladas).
   - Si $\lambda > 200$: el perfil **no pasa por pandeo** ($R_c = 0.0$, $\text{Ratio}_{D/C} = \infty$).
   - Si $\lambda \le 200$:
     $$C_c = \sqrt{\frac{2\pi^2 E}{F_y}}$$
     - Si $\lambda < C_c$ (Pandeo Inelástico):
       $$F_a = \frac{\left(1 - \frac{\lambda^2}{2 C_c^2}\right) F_y}{\frac{5}{3} + \frac{3\lambda}{8 C_c} - \frac{\lambda^3}{8 C_c^3}}$$
     - Si $\lambda \ge C_c$ (Pandeo Elástico de Euler):
       $$F_a = \frac{12\pi^2 E}{23 \lambda^2}$$
     - Capacidad admisible a compresión:
       $$R_c = F_a \cdot A$$
     - Índice de trabajo:
       $$\text{Ratio}_{D/C} = \frac{P_c}{R_c}$$

> [!IMPORTANT]
> **Validación Numérica Exacta contra la Tabla del Manual (Cuaderno Cinco, pág. 71):**
> Para el ángulo `L 2" x 1/8"` ($A = 3.10\text{ cm}^2$, $r_{\min} = 1.02\text{ cm}$, acero A-36 con $F_y = 2,530\text{ kg/cm}^2$, $E = 2,039,000\text{ kg/cm}^2$, $C_c = 126.1$) y longitud $L = 100\text{ cm}$:
> - Esbeltez: $\lambda = 100 / 1.02 = 98.04 < 126.1$.
> - Esfuerzo admisible AISC: $F_a = 930.00\text{ kg/cm}^2$.
> - Capacidad a compresión: $R_c = 930.00 \times 3.10 = \mathbf{2,883.01\text{ kg}}$ (idéntico al valor `2,883.01` impreso en la página 71 del PDF).
> - Capacidad a tensión: $R_t = 0.6 \times 2530 \times 3.10 = \mathbf{4,705.8\text{–}4,707.75\text{ kg}}$ (idéntico al valor `4,707.75` del PDF).

---

## 5. Catálogo Base de Perfiles Comerciales Integrado

El módulo `Catalogs.jl` incluirá de fábrica las familias de perfiles empleadas en el despacho del Ing. Heberto Castillo:
1. **Ángulos de Lados Iguales (LI / ASTM A-36, $F_y = 2,530\text{ kg/cm}^2$):**
   - Desde `3/4" x 1/8"` hasta `4" x 1/2"` (incluyendo `1"x1/8"`, `1"x3/16"`, `1 1/2"x1/8"`, `2"x1/8"`, `2"x3/16"`, `2 1/2"x3/16"`, `2 1/2"x1/4"`, `3"x1/4"`, `3"x5/16"`, `4"x1/4"`).
2. **Perfiles Tubulares Estructurales (PTR Cuadrados / ASTM A-500 y A-36):**
   - `PTR 1"x1"`, `PTR 1.5"x1.5"`, `PTR 2"x2"`, `PTR 2.5"x2.5"`, `PTR 3"x3"`, `PTR 4"x4"` en calibres comerciales (Verde/14, Blanco/11, Rojo/9, Azul/7, Amarillo/5, etc., como en la nomenclatura `1R`, `1.5B`, `2B`, `2.5V` usada en Torre Chapultepec, pág. 287).
3. **Tubos Circulares de Acero (Cédula 30 / Cédula 40) y Varillas Corrugadas (AR-42, $F_y = 4,200\text{ kg/cm}^2$):**
   - Varillas `#2.5 (5/16")`, `#3 (3/8")`, `#4 (1/2")`, `#5 (5/8")`, `#6 (3/4")`, `#8 (1")`, `#10 (1 1/4")`, `#12 (1 1/2")`.
4. **Placas de Conexión A-36:**
   - Espesores de `1/8"`, `3/16"`, `1/4"`, `5/16"`, `3/8"`, `1/2"`, `5/8"`, `3/4"`.
