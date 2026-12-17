; ModuleID = 'codegen-test-024.tpp'
source_filename = "codegen-test-024.tpp"

@fmt = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @func.1(i32 %0, i32 %1) {
entry:
  %r.4 = alloca i32, align 4
  %p1.addr = alloca i32, align 4
  store i32 %0, ptr %p1.addr, align 4
  %p2.addr = alloca i32, align 4
  store i32 %1, ptr %p2.addr, align 4
  %var.load = load i32, ptr %p1.addr, align 4
  %var.load1 = load i32, ptr %p2.addr, align 4
  %add = add i32 %var.load, %var.load1
  store i32 %add, ptr %r.4, align 4
  %var.load2 = load i32, ptr %r.4, align 4
  ret i32 %var.load2
}

define i32 @main() {
entry:
  %x.6 = alloca i32, align 4
  %call = call i32 @func.1(i32 1, i32 2)
  store i32 %call, ptr %x.6, align 4
  %var.load = load i32, ptr %x.6, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load)
  ret i32 0
}

declare i32 @printf(ptr, ...)
