; ModuleID = 'codegen-test-012.tpp'
source_filename = "codegen-test-012.tpp"

@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @soma.1(i32 %0, i32 %1) {
entry:
  %a.addr = alloca i32, align 4
  store i32 %0, ptr %a.addr, align 4
  %b.addr = alloca i32, align 4
  store i32 %1, ptr %b.addr, align 4
  %var.load = load i32, ptr %a.addr, align 4
  %var.load1 = load i32, ptr %b.addr, align 4
  %add = add i32 %var.load, %var.load1
  ret i32 %add
}

define i32 @main() {
entry:
  %c.7 = alloca i32, align 4
  %b.6 = alloca i32, align 4
  %a.5 = alloca i32, align 4
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %a.5)
  %scanf1 = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %b.6)
  %var.load = load i32, ptr %a.5, align 4
  %var.load2 = load i32, ptr %b.6, align 4
  %call = call i32 @soma.1(i32 %var.load, i32 %var.load2)
  store i32 %call, ptr %c.7, align 4
  %var.load3 = load i32, ptr %c.7, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %var.load3)
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
