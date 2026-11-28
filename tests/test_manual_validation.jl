# ==============================================================================
# test_manual_validation.jl — Validación del Motor Julia contra el Manual PDF
# Verifica:
# 1. Tabla de Capacidades AISC de Ángulos L (Cuaderno Cinco, pág. 71)
# 2. Geometría de Traza y Longitud Real de Corte (Cuaderno Cinco, págs. 98-104)
# 3. Tridilosa en W de 10m (53 nudos, 160 barras, 141 DOF — Cuaderno Nueve, pág. 173)
# ==============================================================================

include("../julia_engine/src/TridilosaCore.jl")
using .TridilosaCore
using .TridilosaCore.Catalogs
using .TridilosaCore.GeometryGenerator
using .TridilosaCore.MatrixSolver
using Test

@testset "Validación Manual de Tridilosa (Arq. Javier Castillo / Ing. Heberto Castillo)" begin

    @testset "1. Tabla de Capacidades AISC para Ángulo L = 100 cm (Cuaderno 5, pág. 71)" begin
        cat = get_catalog(:ANGLE)
        # L 3/4" x 1/8": KL/r = 263.16 > 200 -> Capacidad Compresión = 0.00
        p_34 = cat[1]
        c_34 = compute_aisc_capacity(p_34, 100.0)
        @test isapprox(c_34.kl_r, 263.16, atol=0.05)
        @test c_34.cap_comp_kg == 0.0

        # L 2" x 1/8": A = 3.10 cm², r = 1.02 cm -> KL/r = 98.04, Comp = 2883.01 kg, Tens = 4705.8-4707.75 kg
        p_2_18 = cat[5]
        c_2_18 = compute_aisc_capacity(p_2_18, 100.0)
        @test isapprox(c_2_18.kl_r, 98.04, atol=0.05)
        @test isapprox(c_2_18.cap_comp_kg, 2883.01, atol=5.0)
        @test isapprox(c_2_18.cap_tens_kg, 4707.75, atol=5.0)

        # L 2" x 3/16": A = 4.61 cm², r = 1.02 cm -> Comp = 4287.32 kg
        p_2_316 = cat[6]
        c_2_316 = compute_aisc_capacity(p_2_316, 100.0)
        @test isapprox(c_2_316.cap_comp_kg, 4287.32, atol=5.0)
    end

    @testset "2. Longitud Real de Corte y Traza en Placa (Cuaderno 5, págs. 98-99)" begin
        # Ejercicio pág. 98-99: Peralte h = 100 cm, Ancho módulo AM_t = 70.71 cm, PTR/Tubo = 10 cm
        res = compute_real_cut_and_trace(100.0, 70.71, 10.0)
        @test isapprox(res.d_theoretical_cm, 122.474, atol=0.05)
        @test isapprox(res.alpha_deg, 35.264, atol=0.05)
        @test isapprox(res.sec_real, 1.1615, atol=0.005)
        @test isapprox(res.trace_cm, 11.615, atol=0.05)
        @test isapprox(res.real_cut_length_cm, 116.156, atol=0.1)
    end

    @testset "3. Topología Tridilosa en W de 10m x 1m (Cuaderno 9, pág. 173)" begin
        # En el Cuaderno 9: 10 módulos a lo largo x 2 a lo ancho -> 53 Nudos, 160 Piezas, 141 Grados de Libertad libres
        topo = generate_tridilosa_topology(
            topology_type = "W",
            span_x = 10.0,
            span_y = 1.0,
            depth_h = 0.70,
            modules_x = 10,
            modules_y = 2,
            support_mode = "ENDS_X"
        )
        @test length(topo.nodes) == 53
        @test length(topo.bars) == 160

        # Contar grados de libertad libres (53*3 = 159 totales, 6 nudos de apoyo * 3 = 18 restringidos -> 141 libres)
        restrained_dofs = sum(n -> (n.fix_x ? 1 : 0) + (n.fix_y ? 1 : 0) + (n.fix_z ? 1 : 0), topo.nodes)
        free_dofs = 3 * length(topo.nodes) - restrained_dofs
        @test free_dofs == 141
    end
end

println("¡Todas las pruebas de validación contra el Manual de Tridilosa pasaron exitosamente!")
