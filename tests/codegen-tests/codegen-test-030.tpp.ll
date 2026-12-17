; ModuleID = 'codegen-test-030.tpp'
source_filename = "codegen-test-030.tpp"

@vet.1 = global [10 x i32] zeroinitializer
@tam.2 = global i32 10

define void @preencheVetor.3() {
entry:
  %j.5 = alloca i32, align 4
  %i.4 = alloca i32, align 4
  store i32 0, ptr %i.4, align 4
  %var.load = load i32, ptr @tam.2, align 4
  store i32 %var.load, ptr %j.5, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load1 = load i32, ptr %j.5, align 4
  %var.load2 = load i32, ptr %i.4, align 4
  %array.gep = getelementptr [10 x i32], ptr @vet.1, i32 0, i32 %var.load2
  store i32 %var.load1, ptr %array.gep, align 4
  %var.load3 = load i32, ptr %i.4, align 4
  %add = add i32 %var.load3, 1
  store i32 %add, ptr %i.4, align 4
  %var.load4 = load i32, ptr %j.5, align 4
  %sub = sub i32 %var.load4, 1
  store i32 %sub, ptr %j.5, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load5 = load i32, ptr %i.4, align 4
  %var.load6 = load i32, ptr @tam.2, align 4
  %icmp = icmp slt i32 %var.load5, %var.load6
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  ret void
}

define void @bubble_sort.6() {
entry:
  %temp.9 = alloca i32, align 4
  %j.8 = alloca i32, align 4
  %i.7 = alloca i32, align 4
  store i32 0, ptr %i.7, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition23, %entry
  store i32 0, ptr %j.8, align 4
  br label %repeat.body1

repeat.body1:                                     ; preds = %repeat.condition, %repeat.body
  %var.load = load i32, ptr %i.7, align 4
  %array.gep = getelementptr [10 x i32], ptr @vet.1, i32 0, i32 %var.load
  %var.load2 = load i32, ptr %array.gep, align 4
  %var.load3 = load i32, ptr %j.8, align 4
  %array.gep4 = getelementptr [10 x i32], ptr @vet.1, i32 0, i32 %var.load3
  %var.load5 = load i32, ptr %array.gep4, align 4
  %icmp = icmp sgt i32 %var.load2, %var.load5
  br i1 %icmp, label %if.then, label %if.end

if.then:                                          ; preds = %repeat.body1
  %var.load6 = load i32, ptr %i.7, align 4
  %array.gep7 = getelementptr [10 x i32], ptr @vet.1, i32 0, i32 %var.load6
  %var.load8 = load i32, ptr %array.gep7, align 4
  store i32 %var.load8, ptr %temp.9, align 4
  %var.load9 = load i32, ptr %j.8, align 4
  %array.gep10 = getelementptr [10 x i32], ptr @vet.1, i32 0, i32 %var.load9
  %var.load11 = load i32, ptr %array.gep10, align 4
  %var.load12 = load i32, ptr %i.7, align 4
  %array.gep13 = getelementptr [10 x i32], ptr @vet.1, i32 0, i32 %var.load12
  store i32 %var.load11, ptr %array.gep13, align 4
  %var.load14 = load i32, ptr %temp.9, align 4
  %var.load15 = load i32, ptr %j.8, align 4
  %array.gep16 = getelementptr [10 x i32], ptr @vet.1, i32 0, i32 %var.load15
  store i32 %var.load14, ptr %array.gep16, align 4
  br label %if.end

if.end:                                           ; preds = %if.then, %repeat.body1
  %var.load17 = load i32, ptr %j.8, align 4
  %add = add i32 %var.load17, 1
  store i32 %add, ptr %j.8, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %if.end
  %var.load18 = load i32, ptr %j.8, align 4
  %var.load19 = load i32, ptr %i.7, align 4
  %icmp20 = icmp slt i32 %var.load18, %var.load19
  br i1 %icmp20, label %repeat.end, label %repeat.body1

repeat.end:                                       ; preds = %repeat.condition
  %var.load21 = load i32, ptr %i.7, align 4
  %add22 = add i32 %var.load21, 1
  store i32 %add22, ptr %i.7, align 4
  br label %repeat.condition23

repeat.condition23:                               ; preds = %repeat.end
  %var.load25 = load i32, ptr %i.7, align 4
  %var.load26 = load i32, ptr @tam.2, align 4
  %icmp27 = icmp slt i32 %var.load25, %var.load26
  br i1 %icmp27, label %repeat.end24, label %repeat.body

repeat.end24:                                     ; preds = %repeat.condition23
  ret void
}

define i32 @main() {
entry:
  call void @preencheVetor.3()
  call void @bubble_sort.6()
  ret i32 0
}
