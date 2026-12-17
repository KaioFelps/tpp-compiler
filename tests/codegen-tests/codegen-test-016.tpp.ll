; ModuleID = 'codegen-test-016.tpp'
source_filename = "codegen-test-016.tpp"

@A.1 = global [1024 x i32] zeroinitializer
@B.2 = global [1024 x i32] zeroinitializer
@fmt = private unnamed_addr constant [3 x i8] c"%d\00", align 1
@fmt.1 = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @main() {
entry:
  %i.5 = alloca i32, align 4
  %a.4 = alloca i32, align 4
  store i32 0, ptr %i.5, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt, ptr %a.4)
  %var.load = load i32, ptr %a.4, align 4
  %var.load1 = load i32, ptr %i.5, align 4
  %array.gep = getelementptr [1024 x i32], ptr @A.1, i32 0, i32 %var.load1
  store i32 %var.load, ptr %array.gep, align 4
  %var.load2 = load i32, ptr %i.5, align 4
  %add = add i32 %var.load2, 1
  store i32 %add, ptr %i.5, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load3 = load i32, ptr %i.5, align 4
  %icmp = icmp eq i32 %var.load3, 1024
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  store i32 0, ptr %i.5, align 4
  br label %repeat.body4

repeat.body4:                                     ; preds = %repeat.condition12, %repeat.end
  %var.load5 = load i32, ptr %i.5, align 4
  %array.gep6 = getelementptr [1024 x i32], ptr @A.1, i32 0, i32 %var.load5
  %var.load7 = load i32, ptr %array.gep6, align 4
  %var.load8 = load i32, ptr %i.5, align 4
  %sub = sub i32 1023, %var.load8
  %array.gep9 = getelementptr [1024 x i32], ptr @B.2, i32 0, i32 %sub
  store i32 %var.load7, ptr %array.gep9, align 4
  %var.load10 = load i32, ptr %i.5, align 4
  %add11 = add i32 %var.load10, 1
  store i32 %add11, ptr %i.5, align 4
  br label %repeat.condition12

repeat.condition12:                               ; preds = %repeat.body4
  %var.load14 = load i32, ptr %i.5, align 4
  %icmp15 = icmp eq i32 %var.load14, 1024
  br i1 %icmp15, label %repeat.end13, label %repeat.body4

repeat.end13:                                     ; preds = %repeat.condition12
  store i32 0, ptr %i.5, align 4
  br label %repeat.body16

repeat.body16:                                    ; preds = %repeat.condition22, %repeat.end13
  %var.load17 = load i32, ptr %i.5, align 4
  %array.gep18 = getelementptr [1024 x i32], ptr @B.2, i32 0, i32 %var.load17
  %var.load19 = load i32, ptr %array.gep18, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt.1, i32 %var.load19)
  %var.load20 = load i32, ptr %i.5, align 4
  %add21 = add i32 %var.load20, 1
  store i32 %add21, ptr %i.5, align 4
  br label %repeat.condition22

repeat.condition22:                               ; preds = %repeat.body16
  %var.load24 = load i32, ptr %i.5, align 4
  %icmp25 = icmp eq i32 %var.load24, 1024
  br i1 %icmp25, label %repeat.end23, label %repeat.body16

repeat.end23:                                     ; preds = %repeat.condition22
  ret i32 0
}

declare i32 @scanf(ptr, ...)

declare i32 @printf(ptr, ...)
