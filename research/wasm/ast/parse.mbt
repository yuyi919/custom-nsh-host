///|
extern "wasm" fn load_byte(offset : Int32) -> Int32 =
  #| (func (param i32) (result i32) local.get 0 i32.load8_u)

///|
extern "wasm" fn store_byte(offset : Int32, value : Int32) -> Unit =
  #| (func (param i32 i32) local.get 0 local.get 1 i32.store8)

///|
extern "wasm" fn ensure_io() -> Int32 =
  #| (func (result i32)
  #|   memory.size i32.const 3 i32.lt_u
  #|   if i32.const 2 memory.grow drop end
  #|   memory.size)

///|
#export_name("prepare")
pub fn prepare() -> Int32 {
  if ensure_io() >= 3 {
    65536
  } else {
    -1
  }
}

///|
priv struct Parser {
  src : String
  units : ArrayView[UInt16]
  mut pos : Int32
}

///|
fn Parser::peek(self : Parser) -> Int32 {
  if self.pos >= self.src.length() {
    -1
  } else {
    self.units[self.pos].to_int()
  }
}

///|
fn Parser::skip(self : Parser) -> Unit {
  while self.peek() == 32 || self.peek() == 9 || self.peek() == 10 {
    self.pos += 1
  }
}

///|
fn ident(c : Int32) -> Bool {
  (c >= 65 && c <= 90) || (c >= 97 && c <= 122) || c >= 128 || c == 95
}

///|
fn digit(c : Int32) -> Bool {
  c >= 48 && c <= 57
}

///|
fn Parser::expr(self : Parser, min_prec : Int32, depth : Int32) -> Json? {
  if depth > 48 {
    return None
  }
  self.skip()
  let start = self.pos
  let c = self.peek()
  let mut lhs : Json = if c == 40 {
    self.pos += 1
    guard self.expr(0, depth + 1) is Some(node) else { return None }
    self.skip()
    if self.peek() != 41 {
      return None
    }
    self.pos += 1
    node
  } else if digit(c) {
    let mut value = 0.0
    while digit(self.peek()) {
      value = value * 10.0 + (self.peek() - 48).to_double()
      self.pos += 1
    }
    { "kind": "Number", "value": Json::number(value) }
  } else if ident(c) {
    while ident(self.peek()) || digit(self.peek()) {
      self.pos += 1
    }
    {
      "kind": "Name",
      "name": Json::string(
        self.src.clamped_view(start~, end=self.pos).to_owned(),
      ),
    }
  } else {
    return None
  }
  while true {
    self.skip()
    let op = self.peek()
    let prec = match op {
      43 | 45 => 1
      42 | 47 => 2
      _ => -1
    }
    if prec < min_prec {
      break
    }
    self.pos += 1
    guard self.expr(prec + 1, depth + 1) is Some(rhs) else { return None }
    let symbol = match op {
      43 => "+"
      45 => "-"
      42 => "*"
      _ => "/"
    }
    lhs = {
      "kind": "Binary",
      "op": Json::string(symbol),
      "left": lhs,
      "right": rhs,
    }
  }
  Some(lhs)
}

///|
#export_name("parse")
pub fn parse(n : Int32) -> Int32 {
  if n < 0 || n > 4096 || prepare() < 0 {
    return -1
  }
  let input = Bytes::makei(n, i => load_byte(65536 + i).to_byte())
  let text = @utf8.decode_lossy(input)
  let p = Parser::{ src: text, units: text.code_units(), pos: 0, }
  let node = p.expr(0, 0)
  let ast : Json = match node {
    Some(tree) if p.pos == text.length() => tree
    _ => { "kind": "Error", "offset": Json::number(p.pos.to_double()) }
  }
  let out = @utf8.encode(ast.stringify())
  if out.length() > 65536 {
    return -2
  }
  for i in 0..<out.length() {
    store_byte(131072 + i, out[i].to_int())
  }
  out.length()
}
