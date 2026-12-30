//! Small, trusted compute modules. No WASI or imports; each JS object owns its store.
use nsh_core::prelude::*;
use std::sync::LazyLock;
use wasmtime::{
    Config, Engine, Instance, Memory, Module, Store, StoreLimits, StoreLimitsBuilder, Val, ValType,
};

const FUEL: u64 = 5_000_000;
const MAX_BYTES: usize = 8 * 1024 * 1024;
const MAX_MEMORY: usize = 64 * 1024 * 1024;
static COMPILATIONS: crate::background::Limit = crate::background::Limit::new("Wasm", 2);

// Share the compiler, never the store. Each constructor still validates and compiles its own bytes.
static ENGINE: LazyLock<Result<Engine, String>> = LazyLock::new(|| {
    let mut config = Config::new();
    config
        .consume_fuel(true)
        .wasm_reference_types(true)
        .wasm_function_references(true)
        .wasm_gc(true)
        .wasm_simd(true)
        .wasm_memory64(false)
        .wasm_multi_memory(false)
        // The GC heap inherits these reservations. StoreLimits bounds growth for each separately.
        .memory_reservation(MAX_MEMORY as u64)
        .memory_may_move(false);
    Engine::new(&config).map_err(error)
});

/// A core Wasm instance. Call dispose() to release its memory promptly.
#[class]
pub struct WasmInstance {
    store: Store<StoreLimits>,
    instance: Instance,
    memory: Option<Memory>,
}

fn error(e: impl std::fmt::Display) -> String {
    format!("Wasm: {e:#}")
}

impl WasmInstance {
    fn memory(&self) -> Result<Memory, String> {
        self.memory.ok_or_else(|| error("missing memory export"))
    }
}

#[class]
impl WasmInstance {
    /// Compile and instantiate trusted bytes on a worker, including any start function.
    pub async fn instantiate(bytes: Vec<u8>) -> Result<Self, String> {
        COMPILATIONS.run(move || Self::new(bytes)).await
    }

    /// Instantiate synchronously. Prefer WasmInstance.instantiate on interactive paths.
    pub fn new(bytes: Vec<u8>) -> Result<Self, String> {
        if bytes.len() > MAX_BYTES {
            return Err(error("module exceeds 8 MiB"));
        }
        let engine = ENGINE.as_ref().map_err(Clone::clone)?;
        let module = Module::from_binary(engine, &bytes).map_err(error)?;
        if module.imports().next().is_some() {
            return Err(error("imports are not supported"));
        }
        let limits = StoreLimitsBuilder::new()
            .instances(1)
            .memories(1)
            .memory_size(MAX_MEMORY)
            .tables(1)
            .table_elements(65536)
            .build();
        let mut store = Store::new(engine, limits);
        store.limiter(|s| s);
        store.set_fuel(FUEL).map_err(error)?;
        let instance = Instance::new(&mut store, &module, &[]).map_err(error)?;
        let memory = instance.get_memory(&mut store, "memory");
        Ok(Self {
            store,
            instance,
            memory,
        })
    }

    /// Call an i32/f32/f64 export with at most one result.
    pub fn invoke(&mut self, name: String, args: Vec<f64>) -> Result<Option<f64>, String> {
        let func = self
            .instance
            .get_func(&mut self.store, &name)
            .ok_or_else(|| error("missing function export"))?;
        let ty = func.ty(&self.store);
        if ty.params().len() != args.len() {
            return Err(error("wrong argument count"));
        }
        let inputs = ty
            .params()
            .zip(args)
            .map(|(ty, x)| {
                Ok(match ty {
                    ValType::I32 => Val::I32((x.trunc() % 4294967296.0) as i64 as i32),
                    ValType::F32 => Val::F32((x as f32).to_bits()),
                    ValType::F64 => Val::F64(x.to_bits()),
                    _ => return Err(error("unsupported parameter type")),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let mut results = ty.results();
        let mut slot = [Val::I32(0)];
        let output = match (results.next(), results.next()) {
            (None, None) => &mut slot[..0],
            (Some(ValType::I32 | ValType::F32 | ValType::F64), None) => &mut slot[..],
            _ => return Err(error("unsupported result type")),
        };
        self.store.set_fuel(FUEL).map_err(error)?;
        func.call(&mut self.store, &inputs, output).map_err(error)?;
        Ok(output.first().map(|v| match v {
            Val::I32(x) => f64::from(*x),
            Val::F32(x) => f64::from(f32::from_bits(*x)),
            Val::F64(x) => f64::from_bits(*x),
            _ => unreachable!(),
        }))
    }

    /// Copy out of exported linear memory. Views never outlive the call.
    pub fn read(&self, offset: u32, length: u32) -> Result<Vec<u8>, String> {
        if length as usize > MAX_BYTES {
            return Err(error("read exceeds 8 MiB"));
        }
        let start = offset as usize;
        let end = start
            .checked_add(length as usize)
            .ok_or_else(|| error("invalid range"))?;
        self.memory()?
            .data(&self.store)
            .get(start..end)
            .map(|s| s.to_vec())
            .ok_or_else(|| error("out of bounds read"))
    }

    /// Copy bytes into the export named memory.
    pub fn write(&mut self, offset: u32, bytes: Vec<u8>) -> Result<(), String> {
        if bytes.len() > MAX_BYTES {
            return Err(error("write exceeds 8 MiB"));
        }
        self.memory()?
            .write(&mut self.store, offset as usize, &bytes)
            .map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counter() {
        let bytes = include_bytes!("../tests/fixtures/counter.wasm");
        let mut a = WasmInstance::new(bytes.to_vec()).unwrap();
        let b = WasmInstance::new(bytes.to_vec()).unwrap();
        a.write(7, vec![40]).unwrap();
        for n in [41., 42.] {
            assert_eq!(a.invoke("inc".into(), vec![7.]).unwrap(), Some(n));
        }
        assert_eq!(a.read(7, 1).unwrap(), [42]);
        assert_eq!(b.read(7, 1).unwrap(), [0]);
        assert!(a.invoke("bad".into(), vec![]).is_err());
        assert!(a.invoke("inc".into(), vec![]).is_err());
        assert!(a.invoke("inc".into(), vec![65536.]).is_err());
        assert!(a.read(u32::MAX, 2).is_err());
        assert!(a.write(65536, vec![1]).is_err());
        assert!(WasmInstance::new(vec![0]).is_err());
    }
}

#[test]
fn registry_declarations() {
    let json = crate::describe_host(&[crate::registry()]);
    assert!(json.contains("class WasmInstance"));
    assert!(json.contains("static instantiate(bytes: Uint8Array): Promise<WasmInstance>"));
    assert!(json.contains("constructor(bytes: Uint8Array)"));
    assert!(json.contains("read(offset: number, length: number): Uint8Array"));
    assert!(json.contains("dispose(): void"));
}

#[test]
fn rejects_imports_oversized_memory_and_runaway_start() {
    // (module (import "m" "g" (global i32)))
    let imported = b"\0asm\x01\0\0\0\x02\x08\x01\x01m\x01g\x03\x7f\0";
    assert!(
        WasmInstance::new(imported.to_vec())
            .err()
            .unwrap()
            .contains("imports")
    );
    // (module (memory 1025))
    let huge = b"\0asm\x01\0\0\0\x05\x04\x01\0\x81\x08";
    assert!(WasmInstance::new(huge.to_vec()).is_err());
    // (module (func (loop (br 0))) (start 0))
    let infinite = b"\0asm\x01\0\0\0\x01\x04\x01\x60\0\0\x03\x02\x01\0\x08\x01\0\x0a\x09\x01\x07\0\x03\x40\x0c\0\x0b\x0b";
    let err = WasmInstance::new(infinite.to_vec()).err().unwrap();
    assert!(err.contains("fuel"), "{err}");
}

#[test]
fn background_instance_retains_its_store_and_surfaces_errors() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    runtime.block_on(async {
        assert!(WasmInstance::instantiate(vec![0]).await.is_err());
        let bytes = include_bytes!("../tests/fixtures/counter.wasm");
        let mut vm = WasmInstance::instantiate(bytes.to_vec()).await.unwrap();
        vm.write(7, vec![41]).unwrap();
        assert_eq!(vm.invoke("inc".into(), vec![7.]).unwrap(), Some(42.));
        assert_eq!(vm.read(7, 1).unwrap(), [42]);
    });
}

#[test]
fn simd_inside_numeric_export() {
    // MoonBit's ordinary Wasm target also emits SIMD, even with scalar exports.
    // (func (export "lane") (result i32)
    //   (i32x4.extract_lane 0 (i32x4.splat (i32.const 42))))
    let bytes = b"\0asm\x01\0\0\0\x01\x05\x01\x60\0\x01\x7f\x03\x02\x01\0\x07\x08\x01\x04lane\0\0\x0a\x0b\x01\x09\0\x41\x2a\xfd\x11\xfd\x1b\0\x0b";
    let mut vm = WasmInstance::new(bytes.to_vec()).unwrap();
    assert_eq!(vm.invoke("lane".into(), vec![]).unwrap(), Some(42.0));
}

#[test]
fn gc_and_function_references_stay_inside_the_module() {
    let mut vm = WasmInstance::new(include_bytes!("../tests/fixtures/gc.wasm").to_vec()).unwrap();
    assert_eq!(
        vm.invoke("compute".into(), vec![4294967338.]).unwrap(),
        Some(42.)
    );
    assert_eq!(vm.invoke("f32".into(), vec![-1.25]).unwrap(), Some(-1.25));
    assert_eq!(vm.invoke("f64".into(), vec![1.125]).unwrap(), Some(1.125));
    assert!(
        vm.invoke("refIn".into(), vec![0.])
            .unwrap_err()
            .contains("parameter")
    );
    assert!(
        vm.invoke("refOut".into(), vec![])
            .unwrap_err()
            .contains("result")
    );
}

#[test]
fn growth_is_bounded_and_each_call_gets_fresh_fuel() {
    let mut vm = WasmInstance::new(include_bytes!("../tests/fixtures/gc.wasm").to_vec()).unwrap();
    assert_eq!(vm.invoke("grow".into(), vec![1.]).unwrap(), Some(1.));
    vm.write(65536, vec![23]).unwrap();
    assert_eq!(vm.read(65536, 1).unwrap(), [23]);
    assert_eq!(vm.invoke("grow".into(), vec![1023.]).unwrap(), Some(-1.));
    assert!(vm.store.gc_heap_grow((MAX_MEMORY + 1) as u64).is_err());
    assert!(
        vm.invoke("spin".into(), vec![])
            .unwrap_err()
            .contains("fuel")
    );
    assert_eq!(vm.invoke("compute".into(), vec![42.]).unwrap(), Some(42.));
}
