; ModuleID = 'codegen-test-036.tpp'
source_filename = "codegen-test-036.tpp"

@fmt = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define { i32, i32 } @divmod_fn.1(i32 %0, i32 %1) {
entry:
  %r.5 = alloca i32, align 4
  %q.4 = alloca i32, align 4
  %a.addr = alloca i32, align 4
  store i32 %0, ptr %a.addr, align 4
  %b.addr = alloca i32, align 4
  store i32 %1, ptr %b.addr, align 4
  %var.load = load i32, ptr %a.addr, align 4
  %var.load1 = load i32, ptr %b.addr, align 4
  %sdiv = sdiv i32 %var.load, %var.load1
  store i32 %sdiv, ptr %q.4, align 4
  %var.load2 = load i32, ptr %a.addr, align 4
  %var.load3 = load i32, ptr %q.4, align 4
  %var.load4 = load i32, ptr %b.addr, align 4
  %mul = mul i32 %var.load3, %var.load4
  %sub = sub i32 %var.load2, %mul
  store i32 %sub, ptr %r.5, align 4
  %var.load5 = load i32, ptr %q.4, align 4
  %var.load6 = load i32, ptr %r.5, align 4
  %return.insert = insertvalue { i32, i32 } zeroinitializer, i32 %var.load5, 0
  %return.insert7 = insertvalue { i32, i32 } %return.insert, i32 %var.load6, 1
  ret { i32, i32 } %return.insert7
}

define i32 @main() {
entry:
  %r.8 = alloca i32, align 4
  %q.7 = alloca i32, align 4
  %call = call { i32, i32 } @divmod_fn.1(i32 17, i32 5)
  %ret.part = extractvalue { i32, i32 } %call, 0
  %ret.part1 = extractvalue { i32, i32 } %call, 1
  store i32 %ret.part, ptr %q.7, align 4
  store i32 %ret.part1, ptr %r.8, align 4
  %var.load = load i32, ptr %q.7, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load)
  %var.load2 = load i32, ptr %r.8, align 4
  %printf3 = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load2)
  ret i32 0
}

declare i32 @printf(ptr, ...)
