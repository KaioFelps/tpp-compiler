; ModuleID = 'codegen-test-033.tpp'
source_filename = "codegen-test-033.tpp"

@fmt = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @main() {
entry:
  %b.3 = alloca i32, align 4
  %a.2 = alloca i32, align 4
  store i32 10, ptr %a.2, align 4
  store i32 20, ptr %b.3, align 4
  %var.load = load i32, ptr %b.3, align 4
  %var.load1 = load i32, ptr %a.2, align 4
  store i32 %var.load, ptr %a.2, align 4
  store i32 %var.load1, ptr %b.3, align 4
  %var.load2 = load i32, ptr %a.2, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load2)
  %var.load3 = load i32, ptr %b.3, align 4
  %printf4 = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load3)
  ret i32 0
}

declare i32 @printf(ptr, ...)
