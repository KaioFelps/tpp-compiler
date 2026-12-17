; ModuleID = 'codegen-test-010.tpp'
source_filename = "codegen-test-010.tpp"

@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @main() {
entry:
  %c.4 = alloca i32, align 4
  %b.3 = alloca i32, align 4
  %a.2 = alloca i32, align 4
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %a.2)
  %scanf1 = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %b.3)
  %var.load = load i32, ptr %a.2, align 4
  %var.load2 = load i32, ptr %b.3, align 4
  %add = add i32 %var.load, %var.load2
  store i32 %add, ptr %c.4, align 4
  %var.load3 = load i32, ptr %c.4, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %var.load3)
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
