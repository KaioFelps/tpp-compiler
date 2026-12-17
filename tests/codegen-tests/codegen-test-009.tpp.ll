; ModuleID = 'codegen-test-009.tpp'
source_filename = "codegen-test-009.tpp"

@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [3 x i8] c"%f\00", align 1
@fmt.2 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1
@fmt.3 = private unnamed_addr constant [4 x i8] c"%f\0A\00", align 1

define i32 @main() {
entry:
  %y.3 = alloca float, align 4
  %x.2 = alloca i32, align 4
  store i32 0, ptr %x.2, align 4
  store float 0.000000e+00, ptr %y.3, align 4
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %x.2)
  %scanf1 = call i32 (ptr, ...) @scanf(ptr @fmt.1, ptr %y.3)
  %var.load = load i32, ptr %x.2, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.2, i32 %var.load)
  %var.load2 = load float, ptr %y.3, align 4
  %fpext = fpext float %var.load2 to double
  %printf3 = call i32 (ptr, ...) @printf(ptr @fmt.3, double %fpext)
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
