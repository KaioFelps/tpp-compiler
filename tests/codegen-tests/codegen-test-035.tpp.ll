; ModuleID = 'codegen-test-035.tpp'
source_filename = "codegen-test-035.tpp"

@fmt = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @main() {
entry:
  %w.5 = alloca i32, align 4
  %z.4 = alloca i32, align 4
  %y.3 = alloca i32, align 4
  %x.2 = alloca i32, align 4
  store i32 42, ptr %z.4, align 4
  %var.load = load i32, ptr %z.4, align 4
  store i32 %var.load, ptr %y.3, align 4
  %var.load1 = load i32, ptr %y.3, align 4
  store i32 %var.load1, ptr %x.2, align 4
  store i32 7, ptr %z.4, align 4
  %var.load2 = load i32, ptr %z.4, align 4
  store i32 %var.load2, ptr %w.5, align 4
  %var.load3 = load i32, ptr %x.2, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load3)
  %var.load4 = load i32, ptr %y.3, align 4
  %printf5 = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load4)
  %var.load6 = load i32, ptr %z.4, align 4
  %printf7 = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load6)
  %var.load8 = load i32, ptr %w.5, align 4
  %printf9 = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load8)
  ret i32 0
}

declare i32 @printf(ptr, ...)
