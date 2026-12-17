; ModuleID = 'codegen-test-017.tpp'
source_filename = "codegen-test-017.tpp"

@A.1 = global [10 x float] zeroinitializer
@B.2 = global [10 x float] zeroinitializer
@C.3 = global [10 x float] zeroinitializer
@fmt = private unnamed_addr constant [4 x i8] c"%f\0A\00", align 1

define void @somaVetores.4(i32 %0) {
entry:
  %i.6 = alloca i32, align 4
  %n.addr = alloca i32, align 4
  store i32 %0, ptr %n.addr, align 4
  store i32 0, ptr %i.6, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %i.6, align 4
  %array.gep = getelementptr [10 x float], ptr @A.1, i32 0, i32 %var.load
  %var.load1 = load float, ptr %array.gep, align 4
  %var.load2 = load i32, ptr %i.6, align 4
  %array.gep3 = getelementptr [10 x float], ptr @B.2, i32 0, i32 %var.load2
  %var.load4 = load float, ptr %array.gep3, align 4
  %fadd = fadd float %var.load1, %var.load4
  %var.load5 = load i32, ptr %i.6, align 4
  %array.gep6 = getelementptr [10 x float], ptr @C.3, i32 0, i32 %var.load5
  store float %fadd, ptr %array.gep6, align 4
  %var.load7 = load i32, ptr %i.6, align 4
  %add = add i32 %var.load7, 1
  store i32 %add, ptr %i.6, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load8 = load i32, ptr %i.6, align 4
  %var.load9 = load i32, ptr %n.addr, align 4
  %icmp = icmp eq i32 %var.load8, %var.load9
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  ret void
}

define i32 @main() {
entry:
  %i.8 = alloca i32, align 4
  store i32 0, ptr %i.8, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %i.8, align 4
  %array.gep = getelementptr [10 x float], ptr @A.1, i32 0, i32 %var.load
  store float 1.000000e+00, ptr %array.gep, align 4
  %var.load1 = load i32, ptr %i.8, align 4
  %array.gep2 = getelementptr [10 x float], ptr @B.2, i32 0, i32 %var.load1
  store float 1.000000e+00, ptr %array.gep2, align 4
  %var.load3 = load i32, ptr %i.8, align 4
  %add = add i32 %var.load3, 1
  store i32 %add, ptr %i.8, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load4 = load i32, ptr %i.8, align 4
  %icmp = icmp eq i32 %var.load4, 10
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  call void @somaVetores.4(i32 10)
  store i32 0, ptr %i.8, align 4
  br label %repeat.body5

repeat.body5:                                     ; preds = %repeat.condition11, %repeat.end
  %var.load6 = load i32, ptr %i.8, align 4
  %array.gep7 = getelementptr [10 x float], ptr @C.3, i32 0, i32 %var.load6
  %var.load8 = load float, ptr %array.gep7, align 4
  %fpext = fpext float %var.load8 to double
  %printf = call i32 (ptr, ...) @printf(ptr @fmt, double %fpext)
  %var.load9 = load i32, ptr %i.8, align 4
  %add10 = add i32 %var.load9, 1
  store i32 %add10, ptr %i.8, align 4
  br label %repeat.condition11

repeat.condition11:                               ; preds = %repeat.body5
  %var.load13 = load i32, ptr %i.8, align 4
  %icmp14 = icmp eq i32 %var.load13, 10
  br i1 %icmp14, label %repeat.end12, label %repeat.body5

repeat.end12:                                     ; preds = %repeat.condition11
  ret i32 0
}

declare i32 @printf(ptr, ...)
