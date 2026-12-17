; ModuleID = 'codegen-test-027.tpp'
source_filename = "codegen-test-027.tpp"

@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @main() {
entry:
  %resultado.6 = alloca float, align 4
  %int.5 = alloca i32, align 4
  %f.4 = alloca float, align 4
  %i.3 = alloca i32, align 4
  %digitado.2 = alloca i32, align 4
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %digitado.2)
  store i32 1, ptr %i.3, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %i.3, align 4
  %sitofp = sitofp i32 %var.load to float
  %fdiv = fdiv float %sitofp, 2.000000e+00
  store float %fdiv, ptr %f.4, align 4
  %var.load1 = load i32, ptr %i.3, align 4
  %sdiv = sdiv i32 %var.load1, 2
  store i32 %sdiv, ptr %int.5, align 4
  %var.load2 = load float, ptr %f.4, align 4
  %var.load3 = load i32, ptr %int.5, align 4
  %sitofp4 = sitofp i32 %var.load3 to float
  %fsub = fsub float %var.load2, %sitofp4
  store float %fsub, ptr %resultado.6, align 4
  %var.load5 = load float, ptr %resultado.6, align 4
  %fcmp = fcmp ogt float %var.load5, 0.000000e+00
  br i1 %fcmp, label %if.then, label %if.end

if.then:                                          ; preds = %repeat.body
  %var.load6 = load i32, ptr %i.3, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %var.load6)
  br label %if.end

if.end:                                           ; preds = %if.then, %repeat.body
  %var.load7 = load i32, ptr %i.3, align 4
  %add = add i32 %var.load7, 1
  store i32 %add, ptr %i.3, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %if.end
  %var.load8 = load i32, ptr %i.3, align 4
  %var.load9 = load i32, ptr %digitado.2, align 4
  %icmp = icmp sle i32 %var.load8, %var.load9
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
