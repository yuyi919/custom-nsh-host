//! Small, trusted compute modules. No WASI or imports; each JS object owns its store.
use nsh_core::prelude::*;
use wasmi::{
    Config, Engine, Linker, Memory, Module, Store, StoreLimits, StoreLimitsBuilder, Val, ValType,
};

const FUEL: u64 = 5_000_000;
const MAX_BYTES: usize = 8 * 1024 * 1024;

/// A core Wasm instance. Call dispose() to release its memory promptly.
#[class]
pub struct WasmInstance {
    store: Store<StoreLimits>,
    instance: wasmi::Instance,
}

fn error(e: impl std::fmt::Display) -> String {
    format!("Wasm: {e}")
}

impl WasmInstance {
    fn memory(&self) -> Result<Memory, String> {
        self.instance
            .get_memory(&self.store, "memory")
            .ok_or_else(|| error("missing memory export"))
    }
}

#[class]
impl WasmInstance {
    /// Instantiate trusted Wasm bytes without host imports.
    pub fn new(bytes: Vec<u8>) -> Result<Self, String> {
        if bytes.len() > MAX_BYTES {
            return Err(error("module exceeds 8 MiB"));
        }
        let mut config = Config::default();
        config.consume_fuel(true);
        let engine = Engine::new(&config);
        let module = Module::new(&engine, &bytes[..]).map_err(error)?;
        if module.imports().next().is_some() {
            return Err(error("imports are not supported"));
        }
        let limits = StoreLimitsBuilder::new()
            .instances(1)
            .memories(1)
            .memory_size(64 * 1024 * 1024)
            .tables(1)
            .table_elements(65536)
            .build();
        let mut store = Store::new(&engine, limits);
        store.limiter(|s| s);
        store.set_fuel(FUEL).map_err(error)?;
        let instance = Linker::new(&engine)
            .instantiate_and_start(&mut store, &module)
            .map_err(error)?;
        Ok(Self { store, instance })
    }

    /// Call an i32/f32/f64 export with at most one result.
    pub fn invoke(&mut self, name: String, args: Vec<f64>) -> Result<Option<f64>, String> {
        let func = self
            .instance
            .get_func(&self.store, &name)
            .ok_or_else(|| error("missing function export"))?;
        let ty = func.ty(&self.store);
        if ty.params().len() != args.len() {
            return Err(error("wrong argument count"));
        }
        let inputs = ty
            .params()
            .iter()
            .zip(args)
            .map(|(ty, x)| {
                Ok(match ty {
                    ValType::I32 => Val::I32((x.trunc() % 4294967296.0) as i64 as i32),
                    ValType::F32 => Val::F32((x as f32).into()),
                    ValType::F64 => Val::F64(x.into()),
                    _ => return Err(error("unsupported parameter type")),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let mut output = match ty.results() {
            [] => vec![],
            [t @ (ValType::I32 | ValType::F32 | ValType::F64)] => vec![Val::default_for_ty(*t)],
            _ => return Err(error("unsupported result type")),
        };
        self.store.set_fuel(FUEL).map_err(error)?;
        func.call(&mut self.store, &inputs, &mut output)
            .map_err(error)?;
        Ok(output.first().map(|v| match v {
            Val::I32(x) => f64::from(*x),
            Val::F32(x) => f64::from(f32::from(*x)),
            Val::F64(x) => f64::from(*x),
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
fn simd_inside_numeric_export() {
    // MoonBit's ordinary Wasm target also emits SIMD, even with scalar exports.
    // (func (export "lane") (result i32)
    //   (i32x4.extract_lane 0 (i32x4.splat (i32.const 42))))
    let bytes = b"\0asm\x01\0\0\0\x01\x05\x01\x60\0\x01\x7f\x03\x02\x01\0\x07\x08\x01\x04lane\0\0\x0a\x0b\x01\x09\0\x41\x2a\xfd\x11\xfd\x1b\0\x0b";
    let mut vm = WasmInstance::new(bytes.to_vec()).unwrap();
    assert_eq!(vm.invoke("lane".into(), vec![]).unwrap(), Some(42.0));
}
