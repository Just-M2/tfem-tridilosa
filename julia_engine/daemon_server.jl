# ==============================================================================
# daemon_server.jl — Servidor Persistente en Tiempo Real del Motor Julia TFEM
# Mantiene precompilado en RAM el Solver Matricial 3D, HCM y AISC para responder
# en < 10 ms ante cualquier cambio interactivo de dibujo o parámetros en Rust.
# ==============================================================================

include(joinpath(@__DIR__, "src", "TridilosaCore.jl"))
using .TridilosaCore

# Precalentamiento JIT inicial (para que el primer movimiento en la GUI sea instantáneo)
let
    warm_rep = run_full_tridilosa_analysis(
        topology_type = "V",
        span_x = 4.0,
        span_y = 2.0,
        depth_h = 0.50,
        modules_x = 4,
        modules_y = 2
    )
end

println(stdout, "READY")
flush(stdout)

for line in eachline(stdin)
    cmd = strip(line)
    isempty(cmd) && continue
    if cmd == "QUIT"
        break
    end

    try
        parts = split(cmd, '|')
        mode = parts[1]
        if mode == "PARAMETRIC" && length(parts) >= 13
            out_json       = String(parts[2])
            topology_type  = String(parts[3])
            span_x         = parse(Float64, parts[4])
            span_y         = parse(Float64, parts[5])
            depth_h        = parse(Float64, parts[6])
            modules_x      = parse(Int, parts[7])
            modules_y      = parse(Int, parts[8])
            support_mode   = String(parts[9])
            dead_load      = parse(Float64, parts[10])
            live_load      = parse(Float64, parts[11])
            profile_family = Symbol(parts[12])
            auto_design    = lowercase(parts[13]) == "true"

            rep = run_full_tridilosa_analysis(
                topology_type = topology_type,
                span_x = span_x,
                span_y = span_y,
                depth_h = depth_h,
                modules_x = modules_x,
                modules_y = modules_y,
                support_mode = support_mode,
                dead_load_kg_m2 = dead_load,
                live_load_kg_m2 = live_load,
                profile_family = profile_family,
                auto_design = auto_design
            )
            export_report_to_json(rep, out_json)
            println(stdout, "OK|$(round(rep.solve_time_ms, digits=2))|$(length(rep.topology.nodes))|$(length(rep.topology.bars))")
            flush(stdout)

        elseif mode == "CUSTOM" && length(parts) >= 3
            in_tsv   = String(parts[2])
            out_json = String(parts[3])
            rep = load_and_analyze_custom_topology(in_tsv)
            export_report_to_json(rep, out_json)
            println(stdout, "OK|$(round(rep.solve_time_ms, digits=2))|$(length(rep.topology.nodes))|$(length(rep.topology.bars))")
            flush(stdout)
        else
            println(stdout, "ERR|Comando no reconocido: $cmd")
            flush(stdout)
        end
    catch e
        msg = replace(sprint(showerror, e), '\n' => ' ')
        println(stdout, "ERR|$msg")
        flush(stdout)
    end
end
