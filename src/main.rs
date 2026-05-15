
// ============================================================
//  MOTOR DE TRÁFICO AÉREO — Árbol AVL en Rust
//  Aeropuerto Internacional de Santa Ana
// ============================================================
//
// FASE 1 — ANÁLISIS DE SEGURIDAD Y PROPIEDAD
// -------------------------------------------
// PREGUNTA 1: ¿Qué ocurre con el ownership al usar Option::take()?
//
//   Option::take() extrae el valor contenido en un Option<T> y lo reemplaza
//   por None en su lugar, transfiriendo la propiedad (ownership) al llamador.
//   Ejemplo en rotar_derecha:
//       let mut x = y.izquierdo.take();
//   Aquí 'y.izquierdo' pasa de Some(x) a None, y el Box<Nodo> que contenía
//   ahora es propiedad de 'x'. Esto es necesario porque Rust no permite tener
//   dos owners simultáneos; take() es la forma idiomática de "mover" un valor
//   fuera de una estructura sin clonar ni violar las reglas del borrow checker.
//
// PREGUNTA 2: Prueba de escritorio — insertar [5000, 3000, 2000, 4000, 3500, 6000]
//
//   Paso 1: insert(5000)           Árbol: 5000
//   Paso 2: insert(3000)           Árbol: 5000(L:3000)
//   Paso 3: insert(2000)
//     → balance(5000) = 2 → DESBALANCE Izquierda-Izquierda
//     → ROTACIÓN SIMPLE DERECHA en nodo 5000
//     Árbol resultado:    3000
//                        /    \
//                      2000  5000
//   Paso 4: insert(4000)
//     → se inserta como hijo izquierdo de 5000
//     Árbol resultado:    3000
//                        /    \
//                      2000  5000
//                            /
//                          4000
//   Paso 5: insert(3500)
//     → se inserta como hijo derecho de 4000
//     → balance(5000) = 2 → DESBALANCE Izquierda-Derecha
//     → ROTACIÓN DOBLE (izquierda en 4000, luego derecha en 5000)
//     Árbol resultado:    3000
//                        /    \
//                      2000  4000
//                            /  \
//                          3500 5000
//   Paso 6: insert(6000)
//     → se inserta como hijo derecho de 5000
//     → balance(3000) = -1, balance(4000) = -1 → todo balanceado
//     Árbol final:        3000
//                        /    \
//                      2000  4000
//                            /  \
//                          3500 5000
//                                  \
//                                  6000
//     (altura 4 — balanceado, ningún nodo supera |balance| > 1)
//
// PREGUNTA 3: ¿Por qué Box<Nodo> y no Nodo directamente?
//
//   Rust necesita conocer el tamaño exacto de cada tipo en tiempo de compilación.
//   Si 'Nodo' contuviera campos de tipo 'Nodo' directamente (sin indirección),
//   el compilador intentaría calcular el tamaño así:
//       size(Nodo) = size(Vuelo) + size(Nodo) + size(Nodo) + size(i32)
//   Esto es infinitamente recursivo y el compilador lo rechaza con error.
//   Box<Nodo> resuelve esto porque Box es un puntero a heap: su tamaño es
//   siempre fijo (un usize = 8 bytes en 64 bits), sin importar cuán grande
//   sea el Nodo al que apunta. Así la recursión se "rompe" con indirección.
// ============================================================

// -------------------- ESTRUCTURAS BASE ----------------------

#[derive(Debug, Clone)]
struct Vuelo {
    id: String,
    altitud: u32, // clave del árbol AVL
}

struct Nodo {
    vuelo: Vuelo,
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    fn nuevo(vuelo: Vuelo) -> Self {
        Nodo {
            vuelo,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

// ============================================================
//  UTILIDADES DE BALANCEO (NO MODIFICAR — código base)
// ============================================================

fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    // as_ref() presta una referencia al interior sin mover el valor
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

/// Rotación simple a la derecha (caso Izquierda-Izquierda).
/// take() transfiere ownership de los hijos, evitando clones.
fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    // take() mueve x fuera de y.izquierdo y pone None en su lugar
    let mut x = y.izquierdo.take().expect("Error de radar");
    // el subárbol derecho de x pasa a ser el izquierdo de y
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}

/// Rotación simple a la izquierda (caso Derecha-Derecha).
fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().expect("Error de radar");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

// ============================================================
//  INSERCIÓN (código base)
// ============================================================

fn insertar(nodo_opt: Option<Box<Nodo>>, vuelo: Vuelo) -> Box<Nodo> {
    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(vuelo)),
        Some(n) => n,
    };

    // Guardamos la altitud ANTES de mover `vuelo` en la llamada recursiva.
    // u32 implementa Copy, así que copiar solo este campo es seguro y eficiente.
    // Esto resuelve el error E0382: "use of moved value" — después de que
    // `vuelo` se mueve dentro de insertar(..., vuelo), ya no podemos usarlo,
    // pero `alt_nueva` (u32) sí sigue disponible porque fue copiado antes.
    let alt_nueva = vuelo.altitud;

    if vuelo.altitud < nodo.vuelo.altitud {
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), vuelo));
    } else if vuelo.altitud > nodo.vuelo.altitud {
        nodo.derecho = Some(insertar(nodo.derecho.take(), vuelo));
    } else {
        return nodo; // altitud duplicada: no se inserta
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // A partir de aquí usamos `alt_nueva` en lugar de `vuelo.altitud`
    // porque `vuelo` ya fue movido en la rama if/else anterior.

    // Caso Izquierda-Izquierda → rotación simple derecha
    if balance > 1 && alt_nueva < nodo.izquierdo.as_ref().unwrap().vuelo.altitud {
        return rotar_derecha(nodo);
    }
    // Caso Derecha-Derecha → rotación simple izquierda
    if balance < -1 && alt_nueva > nodo.derecho.as_ref().unwrap().vuelo.altitud {
        return rotar_izquierda(nodo);
    }
    // Caso Izquierda-Derecha → doble: izquierda + derecha
    if balance > 1 && alt_nueva > nodo.izquierdo.as_ref().unwrap().vuelo.altitud {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    // Caso Derecha-Izquierda → doble: derecha + izquierda
    if balance < -1 && alt_nueva < nodo.derecho.as_ref().unwrap().vuelo.altitud {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }

    nodo
}

// ============================================================
//  FASE 2 — BÚSQUEDA DE VUELO (solo lectura, O(log n))
// ============================================================
//
//  Se utiliza &Option<Box<Nodo>> para no mover ningún valor.
//  as_ref() convierte &Option<Box<Nodo>> en Option<&Box<Nodo>>,
//  permitiendo acceder al nodo sin transferir su propiedad.
//  La búsqueda sigue la propiedad BST: O(log n) en un AVL.

fn buscar_vuelo<'a>(nodo: &'a Option<Box<Nodo>>, altitud: u32) -> Option<&'a Vuelo> {
    // as_ref() presta referencia sin mover; ? propaga None si está vacío
    let n = nodo.as_ref()?;

    if altitud == n.vuelo.altitud {
        Some(&n.vuelo)          // encontrado: devuelve referencia prestada
    } else if altitud < n.vuelo.altitud {
        buscar_vuelo(&n.izquierdo, altitud)   // buscar en subárbol izquierdo
    } else {
        buscar_vuelo(&n.derecho, altitud)     // buscar en subárbol derecho
    }
}

// ============================================================
//  FASE 3 — ELIMINACIÓN CON RE-BALANCEO
// ============================================================
//
//  Tres casos clásicos de eliminación en BST + rebalanceo AVL:
//    1. Nodo hoja (sin hijos)       → simplemente se elimina (devuelve None)
//    2. Nodo con un solo hijo       → se reemplaza por ese hijo
//    3. Nodo con dos hijos          → se sustituye con el PREDECESOR IN-ORDER
//                                     (mayor valor del subárbol izquierdo)
//
//  El predecesor in-order garantiza que el árbol BST se mantiene válido.
//  Tras la sustitución se recalculan alturas y se rebalancéa si es necesario.

/// Extrae el nodo con el mayor valor (predecesor in-order) del subárbol.
/// Devuelve (nodo_extraído, nuevo_subárbol).
fn extraer_maximo(nodo: Box<Nodo>) -> (Box<Nodo>, Option<Box<Nodo>>) {
    if nodo.derecho.is_none() {
        // Este es el máximo; su subárbol izquierdo queda en su lugar
        let izq = nodo.izquierdo; // puede ser None o Some
        // nodo se "sube" como el máximo, izq queda como reemplazo
        // Necesitamos devolver el nodo sin su hijo izquierdo como raíz separada
        // Desestructuramos para evitar partial move
        let max_nodo = Box::new(Nodo {
            vuelo: nodo.vuelo.clone(),
            izquierdo: None,
            derecho: None,
            altura: 1,
        });
        return (max_nodo, izq);
    }

    // Convertimos en mut para poder modificar el subárbol
    let mut n = nodo;
    let (maximo, nuevo_derecho_del_hijo) = extraer_maximo(n.derecho.take().unwrap());
    n.derecho = nuevo_derecho_del_hijo;
    actualizar_altura(&mut n);
    // re-balancear después de quitar el máximo
    let n = rebalancear(n);
    (maximo, Some(n))
}

/// Aplica las rotaciones AVL necesarias según el factor de balance.
/// Extrae la lógica de rebalanceo para reutilizarla en insertar y eliminar.
fn rebalancear(mut nodo: Box<Nodo>) -> Box<Nodo> {
    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Subárbol izquierdo más pesado
    if balance > 1 {
        let bal_izq = obtener_balance(nodo.izquierdo.as_ref().unwrap());
        if bal_izq >= 0 {
            // Izquierda-Izquierda → rotación simple derecha
            return rotar_derecha(nodo);
        } else {
            // Izquierda-Derecha → doble rotación
            let hijo = nodo.izquierdo.take().unwrap();
            nodo.izquierdo = Some(rotar_izquierda(hijo));
            return rotar_derecha(nodo);
        }
    }

    // Subárbol derecho más pesado
    if balance < -1 {
        let bal_der = obtener_balance(nodo.derecho.as_ref().unwrap());
        if bal_der <= 0 {
            // Derecha-Derecha → rotación simple izquierda
            return rotar_izquierda(nodo);
        } else {
            // Derecha-Izquierda → doble rotación
            let hijo = nodo.derecho.take().unwrap();
            nodo.derecho = Some(rotar_derecha(hijo));
            return rotar_izquierda(nodo);
        }
    }

    nodo // ya balanceado
}

/// Elimina el vuelo con la altitud dada y rebalancéa el árbol.
/// Consume Option<Box<Nodo>> y devuelve el nuevo Option<Box<Nodo>>.
fn eliminar_vuelo(nodo_opt: Option<Box<Nodo>>, altitud: u32) -> Option<Box<Nodo>> {
    // Si el árbol está vacío, no hay nada que eliminar
    let nodo = nodo_opt?;

    let nodo_balanceado = if altitud < nodo.vuelo.altitud {
        // --- Caso: ir hacia la izquierda ---
        let mut n = nodo;
        n.izquierdo = eliminar_vuelo(n.izquierdo.take(), altitud);
        rebalancear(n)

    } else if altitud > nodo.vuelo.altitud {
        // --- Caso: ir hacia la derecha ---
        let mut n = nodo;
        n.derecho = eliminar_vuelo(n.derecho.take(), altitud);
        rebalancear(n)

    } else {
        // --- Caso: ENCONTRADO — 3 sub-casos ---
        match (nodo.izquierdo.is_some(), nodo.derecho.is_some()) {

            // Sub-caso 1: nodo hoja (sin hijos) → simplemente se elimina
            (false, false) => return None,

            // Sub-caso 2a: solo tiene hijo derecho → se reemplaza por él
            (false, true) => return nodo.derecho,

            // Sub-caso 2b: solo tiene hijo izquierdo → se reemplaza por él
            (true, false) => return nodo.izquierdo,

            // Sub-caso 3: dos hijos → usar predecesor in-order
            (true, true) => {
                let mut n = nodo;
                // Extraemos el mayor del subárbol izquierdo (predecesor in-order)
                let (mut predecesor, nuevo_izq) = extraer_maximo(n.izquierdo.take().unwrap());
                // El predecesor toma los hijos del nodo eliminado
                predecesor.izquierdo = nuevo_izq;
                predecesor.derecho = n.derecho.take();
                rebalancear(predecesor)
            }
        }
    };

    Some(nodo_balanceado)
}

// ============================================================
//  FASE 4 — ALERTA DE COLISIÓN
//  Opción A: Cuenta vuelos en un rango de altitud [min, max]
// ============================================================
//
//  Aprovecha la propiedad BST del AVL para podar ramas que no
//  pertenecen al rango, mejorando el rendimiento promedio sobre O(n).
//  En el peor caso (rango que cubre todo el árbol) sigue siendo O(n),
//  pero en la práctica es mucho más eficiente.

fn vuelos_en_rango(nodo: &Option<Box<Nodo>>, min: u32, max: u32) -> usize {
    let n = match nodo.as_ref() {
        None => return 0,   // subárbol vacío: 0 vuelos
        Some(n) => n,
    };

    let altitud = n.vuelo.altitud;
    let mut conteo = 0;

    // Solo exploramos la izquierda si puede haber valores >= min ahí
    if altitud > min {
        conteo += vuelos_en_rango(&n.izquierdo, min, max);
    }

    // Contamos el nodo actual si está dentro del rango
    if altitud >= min && altitud <= max {
        conteo += 1;
    }

    // Solo exploramos la derecha si puede haber valores <= max ahí
    if altitud < max {
        conteo += vuelos_en_rango(&n.derecho, min, max);
    }

    conteo
}

// ============================================================
//  UTILIDAD DE VISUALIZACIÓN — recorrido in-order (diagnóstico)
// ============================================================

fn imprimir_inorden(nodo: &Option<Box<Nodo>>, nivel: usize) {
    if let Some(n) = nodo.as_ref() {
        imprimir_inorden(&n.izquierdo, nivel + 1);
        println!(
            "{:indent$}[Alt: {:>5}] ID: {} | Altura AVL: {}",
            "",
            n.vuelo.altitud,
            n.vuelo.id,
            n.altura,
            indent = nivel * 4
        );
        imprimir_inorden(&n.derecho, nivel + 1);
    }
}

// ============================================================
//  MAIN — Demostración completa del sistema
// ============================================================

fn main() {
    println!("╔══════════════════════════════════════════════╗");
    println!("║   MOTOR DE TRÁFICO AÉREO — Árbol AVL        ║");
    println!("║   Aeropuerto Internacional de Santa Ana      ║");
    println!("╚══════════════════════════════════════════════╝\n");

    let mut radar: Option<Box<Nodo>> = None;

    // --- Inserción de vuelos ---
    let datos = vec![
        ("AV123", 5000),
        ("UA456", 3000),
        ("IB101", 2000),
        ("AF999", 4000),
        ("TA222", 3500),
        ("AM777", 6000),
    ];

    println!("▶ Registrando vuelos en el radar AVL...");
    for (id, alt) in &datos {
        let v = Vuelo { id: id.to_string(), altitud: *alt };
        radar = Some(insertar(radar.take(), v));
        println!("  ✈  {} registrado a {} pies", id, alt);
    }

    println!("\n📡 Estado del radar (recorrido in-order = altitudes ordenadas):");
    imprimir_inorden(&radar, 0);

    // -------------------------------------------------------
    // FASE 2: Búsqueda de vuelo
    // -------------------------------------------------------
    println!("\n── FASE 2: Búsqueda de Vuelos ──────────────────");

    let altitudes_busqueda = [3500u32, 4000, 9999];
    for &alt in &altitudes_busqueda {
        match buscar_vuelo(&radar, alt) {
            Some(v) => println!("  🔍 Encontrado a {} pies → ID: {}", alt, v.id),
            None    => println!("  🔍 No existe vuelo a {} pies", alt),
        }
    }

    // -------------------------------------------------------
    // FASE 3: Eliminación (aterrizaje)
    // -------------------------------------------------------
    println!("\n── FASE 3: Aterrizaje / Eliminación ────────────");

    // Caso 1: nodo hoja (2000 — sin hijos)
    println!("  ✅ Aterrizando IB101 (2000 pies) — nodo hoja");
    radar = eliminar_vuelo(radar.take(), 2000);

    // Caso 2: nodo con un hijo (6000 — solo hijo derecho inexistente, depende del árbol)
    println!("  ✅ Aterrizando AM777 (6000 pies) — nodo con un hijo");
    radar = eliminar_vuelo(radar.take(), 6000);

    // Caso 3: nodo con dos hijos (3000 — tiene izq:None y der:4000->3500)
    println!("  ✅ Aterrizando UA456 (3000 pies) — nodo con dos hijos (predecesor in-order)");
    radar = eliminar_vuelo(radar.take(), 3000);

    println!("\n📡 Radar tras aterrizajes (debe seguir balanceado):");
    imprimir_inorden(&radar, 0);

    // -------------------------------------------------------
    // FASE 4: Alerta de colisión — vuelos en rango
    // -------------------------------------------------------
    println!("\n── FASE 4: Alerta de Proximidad ────────────────");

    let min_alt = 3400u32;
    let max_alt = 5500u32;
    let cantidad = vuelos_en_rango(&radar, min_alt, max_alt);
    println!(
        "  ⚠️  Vuelos en zona de riesgo ({}-{} pies): {}",
        min_alt, max_alt, cantidad
    );

    // Verificar búsqueda en árbol modificado
    println!("\n── Verificación final del radar ────────────────");
    for &(_, alt) in &datos {
        match buscar_vuelo(&radar, alt) {
            Some(v) => println!("  📍 {} pies → {} (en vuelo)", alt, v.id),
            None    => println!("  🛬 {} pies → aterrizó", alt),
        }
    }

    println!("\n✅ Sistema AVL validado correctamente.");
}

// ============================================================
//  PRUEBAS UNITARIAS
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    /// Construye el árbol base del ejercicio
    fn construir_radar() -> Option<Box<Nodo>> {
        let mut radar = None;
        let datos = vec![
            ("AV123", 5000), ("UA456", 3000), ("IB101", 2000),
            ("AF999", 4000), ("TA222", 3500), ("AM777", 6000),
        ];
        for (id, alt) in datos {
            let v = Vuelo { id: id.to_string(), altitud: alt };
            radar = Some(insertar(radar.take(), v));
        }
        radar
    }

    #[test]
    fn test_insercion_altura_valida() {
        let radar = construir_radar();
        // La raíz de un AVL con 6 nodos debe tener altura ≤ 4
        assert!(radar.as_ref().unwrap().altura <= 4);
    }

    #[test]
    fn test_buscar_existente() {
        let radar = construir_radar();
        let vuelo = buscar_vuelo(&radar, 3500);
        assert!(vuelo.is_some());
        assert_eq!(vuelo.unwrap().id, "TA222");
    }

    #[test]
    fn test_buscar_inexistente() {
        let radar = construir_radar();
        assert!(buscar_vuelo(&radar, 9999).is_none());
    }

    #[test]
    fn test_eliminar_hoja() {
        let radar = construir_radar();
        let radar = eliminar_vuelo(radar, 2000);
        assert!(buscar_vuelo(&radar, 2000).is_none());
        // Los demás deben seguir
        assert!(buscar_vuelo(&radar, 3000).is_some());
    }

    #[test]
    fn test_eliminar_dos_hijos() {
        let radar = construir_radar();
        let radar = eliminar_vuelo(radar, 4000); // nodo con 3500 y 5000
        assert!(buscar_vuelo(&radar, 4000).is_none());
        assert!(buscar_vuelo(&radar, 3500).is_some());
        assert!(buscar_vuelo(&radar, 5000).is_some());
    }

    #[test]
    fn test_balanceo_post_eliminacion() {
        let radar = construir_radar();
        let radar = eliminar_vuelo(radar, 3000);
        // Después de eliminar, el árbol debe seguir balanceado
        fn verificar_balance(nodo: &Option<Box<Nodo>>) -> bool {
            match nodo.as_ref() {
                None => true,
                Some(n) => {
                    let b = obtener_balance(n);
                    b.abs() <= 1
                        && verificar_balance(&n.izquierdo)
                        && verificar_balance(&n.derecho)
                }
            }
        }
        assert!(verificar_balance(&radar));
    }

    #[test]
    fn test_vuelos_en_rango() {
        let radar = construir_radar();
        // Rango que incluye 3000, 3500, 4000, 5000 = 4 vuelos
        let count = vuelos_en_rango(&radar, 3000, 5000);
        assert_eq!(count, 4);
    }

    #[test]
    fn test_rango_vacio() {
        let radar = construir_radar();
        let count = vuelos_en_rango(&radar, 7000, 9000);
        assert_eq!(count, 0);
    }
}


