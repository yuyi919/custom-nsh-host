;; Source for counter.wasm. Rebuild with wat2wasm counter.wat -o counter.wasm.
(module
  (memory (export "memory") 1 1)
  (func (export "inc") (param i32) (result i32)
    (i32.store8 (local.get 0) (i32.add (i32.load8_u (local.get 0)) (i32.const 1)))
    (i32.load8_u (local.get 0))))
