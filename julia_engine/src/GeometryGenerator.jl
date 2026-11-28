# ==============================================================================
# GeometryGenerator.jl — Generador Paramétrico de Topología de TRIDILOSA
# Soporta configuraciones en V, W, X (1, 2 o más lechos), apoyos y cargas
# ==============================================================================

module GeometryGenerator

export Node3D, Bar3D, TridilosaTopology, generate_tridilosa_topology

mutable struct Node3D
    id::Int
    x::Float64
    y::Float64
    z::Float64
    layer::String        # "TOP", "MID", "BOTTOM"
    grid_i::Int
    grid_j::Int
    fix_x::Bool
    fix_y::Bool
    fix_z::Bool
    load_x_kg::Float64
    load_y_kg::Float64
    load_z_kg::Float64
    tributary_area_m2::Float64
end

mutable struct Bar3D
    id::Int
    node_i::Int
    node_j::Int
    role::String         # "cs", "ts", "ci", "ti", "d", "v"
    module_x::Int
    module_y::Int
    length_m::Float64
    assigned_profile::String
    area_cm2::Float64
    E_kg_cm2::Float64
end

struct TridilosaTopology
    topology_type::String # "V", "W", "X"
    span_x::Float64
    span_y::Float64
    depth_h::Float64
    modules_x::Int
    modules_y::Int
    num_layers::Int
    module_len_x::Float64
    module_wid_y::Float64
    diag_len_m::Float64
    secant_ratio::Float64
    nodes::Vector{Node3D}
    bars::Vector{Bar3D}
end

"""
    generate_tridilosa_topology(;
        topology_type::String = "V",
        span_x::Float64 = 10.0,
        span_y::Float64 = 5.0,
        depth_h::Float64 = 0.70,
        modules_x::Int = 10,
        modules_y::Int = 5,
        support_mode::String = "ENDS_X", # "ENDS_X", "PERIMETER", "FOUR_CORNERS", "CANTILEVER_X"
        cantilever_modules::Int = 2,
        total_load_kg_m2::Float64 = 500.0,
        default_profile::String = "2\" x 1/8\"",
        default_area_cm2::Float64 = 3.10
    ) -> TridilosaTopology

Genera los nodos y barras 3D de una Tridilosa en configuración "V", "W" o "X".
"""
function generate_tridilosa_topology(;
    topology_type::String = "V",
    span_x::Float64 = 10.0,
    span_y::Float64 = 5.0,
    depth_h::Float64 = 0.70,
    modules_x::Int = 10,
    modules_y::Int = 5,
    support_mode::String = "ENDS_X",
    cantilever_modules::Int = 2,
    total_load_kg_m2::Float64 = 500.0,
    default_profile::String = "2\" x 1/8\"",
    default_area_cm2::Float64 = 3.10
)::TridilosaTopology

    Nx = max(modules_x, 1)
    Ny = topology_type == "W" ? max(modules_y, 2) : max(modules_y, 1)
    LM = span_x / Nx
    AM = span_y / Ny

    nodes = Node3D[]
    bars = Bar3D[]
    E_default = 2_039_000.0

    # Matrices auxiliares para indexar IDs de nodos
    top_node_ids = zeros(Int, Nx + 1, Ny + 1)

    # 1. Crear Nodos del Cordón Superior (z = depth_h)
    for j in 0:Ny, i in 0:Nx
        id = length(nodes) + 1
        x = i * LM
        y = j * AM
        z = depth_h

        # Área tributaria según posición (interior = 1.0, borde = 0.5, esquina = 0.25 de LM*AM)
        wx = (i == 0 || i == Nx) ? 0.5 : 1.0
        wy = (j == 0 || j == Ny) ? 0.5 : 1.0
        trib_area = wx * wy * (LM * AM)
        pz = -total_load_kg_m2 * trib_area

        push!(nodes, Node3D(id, x, y, z, "TOP", i, j, false, false, false, 0.0, 0.0, pz, trib_area))
        top_node_ids[i + 1, j + 1] = id
    end

    if topology_type == "V" || topology_type == "W"
        # En V o W: Nodos inferiores en el centro de cada celda (i+0.5, j+0.5) en z = 0.0
        bot_node_ids = zeros(Int, Nx, Ny)
        for j in 1:Ny, i in 1:Nx
            id = length(nodes) + 1
            x = (i - 0.5) * LM
            y = (j - 0.5) * AM
            z = 0.0
            push!(nodes, Node3D(id, x, y, z, "BOTTOM", i, j, false, false, false, 0.0, 0.0, 0.0, 0.0))
            bot_node_ids[i, j] = id
        end

        # Barras longitudinales superiores (cs)
        for j in 0:Ny, i in 1:Nx
            n1 = top_node_ids[i, j + 1]
            n2 = top_node_ids[i + 1, j + 1]
            push!(bars, Bar3D(length(bars) + 1, n1, n2, "cs", i, j + 1, LM, default_profile, default_area_cm2, E_default))
        end

        # Barras transversales superiores (ts)
        for j in 1:Ny, i in 0:Nx
            n1 = top_node_ids[i + 1, j]
            n2 = top_node_ids[i + 1, j + 1]
            push!(bars, Bar3D(length(bars) + 1, n1, n2, "ts", max(i, 1), j, AM, default_profile, default_area_cm2, E_default))
        end

        # Barras longitudinales inferiores (ci)
        for j in 1:Ny, i in 1:(Nx - 1)
            n1 = bot_node_ids[i, j]
            n2 = bot_node_ids[i + 1, j]
            push!(bars, Bar3D(length(bars) + 1, n1, n2, "ci", i, j, LM, default_profile, default_area_cm2, E_default))
        end

        # Barras transversales inferiores (ti)
        for j in 1:(Ny - 1), i in 1:Nx
            n1 = bot_node_ids[i, j]
            n2 = bot_node_ids[i, j + 1]
            push!(bars, Bar3D(length(bars) + 1, n1, n2, "ti", i, j, AM, default_profile, default_area_cm2, E_default))
        end

        # Diagonales espaciales (d) — 4 por pirámide
        diag_len = sqrt((0.5 * LM)^2 + (0.5 * AM)^2 + depth_h^2)
        for j in 1:Ny, i in 1:Nx
            nb = bot_node_ids[i, j]
            corners = [
                top_node_ids[i, j],
                top_node_ids[i + 1, j],
                top_node_ids[i, j + 1],
                top_node_ids[i + 1, j + 1]
            ]
            for nt in corners
                push!(bars, Bar3D(length(bars) + 1, nb, nt, "d", i, j, diag_len, default_profile, default_area_cm2, E_default))
            end
        end

        num_layers = 1
        secant_ratio = diag_len / depth_h

    else # topology_type == "X" (Dos lechos con nodos intermedios y malla inferior completa)
        mid_node_ids = zeros(Int, Nx, Ny)
        bot_grid_ids = zeros(Int, Nx + 1, Ny + 1)

        # Nodos intermedios (piñas centrales en z = depth_h / 2)
        for j in 1:Ny, i in 1:Nx
            id = length(nodes) + 1
            x = (i - 0.5) * LM
            y = (j - 0.5) * AM
            z = 0.5 * depth_h
            push!(nodes, Node3D(id, x, y, z, "MID", i, j, false, false, false, 0.0, 0.0, 0.0, 0.0))
            mid_node_ids[i, j] = id
        end

        # Nodos inferiores en rejilla completa (z = 0.0)
        for j in 0:Ny, i in 0:Nx
            id = length(nodes) + 1
            x = i * LM
            y = j * AM
            z = 0.0
            push!(nodes, Node3D(id, x, y, z, "BOTTOM", i, j, false, false, false, 0.0, 0.0, 0.0, 0.0))
            bot_grid_ids[i + 1, j + 1] = id
        end

        # Cuerdas superiores (cs, ts) e inferiores (ci, ti)
        for j in 0:Ny, i in 1:Nx
            push!(bars, Bar3D(length(bars) + 1, top_node_ids[i, j + 1], top_node_ids[i + 1, j + 1], "cs", i, j + 1, LM, default_profile, default_area_cm2, E_default))
            push!(bars, Bar3D(length(bars) + 1, bot_grid_ids[i, j + 1], bot_grid_ids[i + 1, j + 1], "ci", i, j + 1, LM, default_profile, default_area_cm2, E_default))
        end
        for j in 1:Ny, i in 0:Nx
            push!(bars, Bar3D(length(bars) + 1, top_node_ids[i + 1, j], top_node_ids[i + 1, j + 1], "ts", max(i, 1), j, AM, default_profile, default_area_cm2, E_default))
            push!(bars, Bar3D(length(bars) + 1, bot_grid_ids[i + 1, j], bot_grid_ids[i + 1, j + 1], "ti", max(i, 1), j, AM, default_profile, default_area_cm2, E_default))
        end

        # Atiesadores verticales en los bordes (v)
        for j in 0:Ny, i in 0:Nx
            if i == 0 || i == Nx || j == 0 || j == Ny
                push!(bars, Bar3D(length(bars) + 1, bot_grid_ids[i + 1, j + 1], top_node_ids[i + 1, j + 1], "v", max(i, 1), max(j, 1), depth_h, default_profile, default_area_cm2, E_default))
            end
        end

        # 8 Diagonales por módulo (4 del nodo intermedio hacia arriba y 4 hacia abajo)
        half_h = 0.5 * depth_h
        diag_len = sqrt((0.5 * LM)^2 + (0.5 * AM)^2 + half_h^2)
        for j in 1:Ny, i in 1:Nx
            nm = mid_node_ids[i, j]
            top_corners = [top_node_ids[i, j], top_node_ids[i + 1, j], top_node_ids[i, j + 1], top_node_ids[i + 1, j + 1]]
            bot_corners = [bot_grid_ids[i, j], bot_grid_ids[i + 1, j], bot_grid_ids[i, j + 1], bot_grid_ids[i + 1, j + 1]]
            for nt in top_corners
                push!(bars, Bar3D(length(bars) + 1, nm, nt, "d", i, j, diag_len, default_profile, default_area_cm2, E_default))
            end
            for nb in bot_corners
                push!(bars, Bar3D(length(bars) + 1, nb, nm, "d", i, j, diag_len, default_profile, default_area_cm2, E_default))
            end
        end

        num_layers = 2
        secant_ratio = diag_len / half_h
    end

    # 2. Aplicar Condiciones de Apoyo (Restricciones Cinemáticas Estables en 3D)
    apply_supports!(nodes, top_node_ids, Nx, Ny, support_mode, cantilever_modules)

    return TridilosaTopology(
        topology_type, span_x, span_y, depth_h, Nx, Ny, num_layers,
        LM, AM, diag_len, secant_ratio, nodes, bars
    )
end

function apply_supports!(nodes::Vector{Node3D}, top_node_ids::Matrix{Int}, Nx::Int, Ny::Int, support_mode::String, cantilever_modules::Int)
    if support_mode == "PERIMETER"
        for j in 0:Ny, i in 0:Nx
            if i == 0 || i == Nx || j == 0 || j == Ny
                nid = top_node_ids[i + 1, j + 1]
                nodes[nid].fix_z = true
                nodes[nid].fix_x = true
                nodes[nid].fix_y = true
            end
        end
    elseif support_mode == "FOUR_CORNERS"
        corners = [
            top_node_ids[1, 1],
            top_node_ids[Nx + 1, 1],
            top_node_ids[1, Ny + 1],
            top_node_ids[Nx + 1, Ny + 1]
        ]
        for nid in corners
            nodes[nid].fix_x = true
            nodes[nid].fix_y = true
            nodes[nid].fix_z = true
        end
    elseif support_mode == "CANTILEVER_X"
        c = clamp(cantilever_modules, 1, div(Nx - 1, 2))
        for j in 0:Ny
            n_left = top_node_ids[c + 1, j + 1]
            n_right = top_node_ids[Nx + 1 - c, j + 1]
            nodes[n_left].fix_x = true
            nodes[n_left].fix_y = true
            nodes[n_left].fix_z = true
            nodes[n_right].fix_x = true
            nodes[n_right].fix_y = true
            nodes[n_right].fix_z = true
        end
    else # "ENDS_X" (Simplemente apoyada en los dos extremos X = 0 y X = L)
        for j in 0:Ny
            n_left = top_node_ids[1, j + 1]
            n_right = top_node_ids[Nx + 1, j + 1]
            nodes[n_left].fix_x = true
            nodes[n_left].fix_y = true
            nodes[n_left].fix_z = true
            # Apoyo derecho restringido en X, Y, Z (como en el ejemplo del Cuaderno 9: 3x3x2 = 18 DOF restringidos)
            nodes[n_right].fix_x = true
            nodes[n_right].fix_y = true
            nodes[n_right].fix_z = true
        end
    end
end

end # module GeometryGenerator
