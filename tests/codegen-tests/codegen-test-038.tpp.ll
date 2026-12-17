; ModuleID = 'codegen-test-038.tpp'
source_filename = "codegen-test-038.tpp"

@fmt = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @main() {
entry:
  %soma.4 = alloca i32, align 4
  %m.3 = alloca [2 x [2 x i32]], align 4
  %v.2 = alloca [5 x i32], align 4
  store [5 x i32] zeroinitializer, ptr %v.2, align 4
  %array.init.gep = getelementptr [5 x i32], ptr %v.2, i32 0, i32 0
  store i32 1, ptr %array.init.gep, align 4
  %array.init.gep1 = getelementptr [5 x i32], ptr %v.2, i32 0, i32 1
  store i32 2, ptr %array.init.gep1, align 4
  store [2 x [2 x i32]] zeroinitializer, ptr %m.3, align 4
  %array.init.gep2 = getelementptr [2 x [2 x i32]], ptr %m.3, i32 0, i32 0
  store [2 x i32] zeroinitializer, ptr %array.init.gep2, align 4
  %array.init.gep3 = getelementptr [2 x i32], ptr %array.init.gep2, i32 0, i32 0
  store i32 10, ptr %array.init.gep3, align 4
  %array.init.gep4 = getelementptr [2 x i32], ptr %array.init.gep2, i32 0, i32 1
  store i32 20, ptr %array.init.gep4, align 4
  %array.init.gep5 = getelementptr [2 x [2 x i32]], ptr %m.3, i32 0, i32 1
  store [2 x i32] zeroinitializer, ptr %array.init.gep5, align 4
  %array.init.gep6 = getelementptr [2 x i32], ptr %array.init.gep5, i32 0, i32 0
  store i32 30, ptr %array.init.gep6, align 4
  %array.init.gep7 = getelementptr [2 x i32], ptr %array.init.gep5, i32 0, i32 1
  store i32 40, ptr %array.init.gep7, align 4
  %array.gep = getelementptr [5 x i32], ptr %v.2, i32 0, i32 0
  %var.load = load i32, ptr %array.gep, align 4
  %array.gep8 = getelementptr [5 x i32], ptr %v.2, i32 0, i32 1
  %var.load9 = load i32, ptr %array.gep8, align 4
  %add = add i32 %var.load, %var.load9
  %array.gep10 = getelementptr [5 x i32], ptr %v.2, i32 0, i32 2
  %var.load11 = load i32, ptr %array.gep10, align 4
  %add12 = add i32 %add, %var.load11
  %array.gep13 = getelementptr [5 x i32], ptr %v.2, i32 0, i32 3
  %var.load14 = load i32, ptr %array.gep13, align 4
  %add15 = add i32 %add12, %var.load14
  %array.gep16 = getelementptr [5 x i32], ptr %v.2, i32 0, i32 4
  %var.load17 = load i32, ptr %array.gep16, align 4
  %add18 = add i32 %add15, %var.load17
  store i32 %add18, ptr %soma.4, align 4
  %var.load19 = load i32, ptr %soma.4, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load19)
  %array.gep20 = getelementptr [2 x [2 x i32]], ptr %m.3, i32 0, i32 0, i32 1
  %var.load21 = load i32, ptr %array.gep20, align 4
  %array.gep22 = getelementptr [2 x [2 x i32]], ptr %m.3, i32 0, i32 1, i32 0
  %var.load23 = load i32, ptr %array.gep22, align 4
  %add24 = add i32 %var.load21, %var.load23
  %printf25 = call i32 (ptr, ...) @printf(ptr @fmt, i32 %add24)
  ret i32 0
}

declare i32 @printf(ptr, ...)
