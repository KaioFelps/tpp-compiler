; ModuleID = 'codegen-test-031.tpp'
source_filename = "codegen-test-031.tpp"

@i.1 = global i32 0
@j.2 = global i32 0
@x.3 = global i32 0
@tam.4 = global i32 10
@vet.5 = global [10 x i32] zeroinitializer
@fmt = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define void @insert_sort.6() {
entry:
  store i32 2, ptr @i.1, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition27, %entry
  %var.load = load i32, ptr @i.1, align 4
  %array.gep = getelementptr [10 x i32], ptr @vet.5, i32 0, i32 %var.load
  %var.load1 = load i32, ptr %array.gep, align 4
  store i32 %var.load1, ptr @x.3, align 4
  %var.load2 = load i32, ptr @i.1, align 4
  %sub = sub i32 %var.load2, 1
  store i32 %sub, ptr @j.2, align 4
  %var.load3 = load i32, ptr @x.3, align 4
  store i32 %var.load3, ptr @vet.5, align 4
  %var.load4 = load i32, ptr @x.3, align 4
  %var.load5 = load i32, ptr @j.2, align 4
  %array.gep6 = getelementptr [10 x i32], ptr @vet.5, i32 0, i32 %var.load5
  %var.load7 = load i32, ptr %array.gep6, align 4
  %icmp = icmp slt i32 %var.load4, %var.load7
  br i1 %icmp, label %if.then, label %if.end

if.then:                                          ; preds = %repeat.body
  br label %repeat.body8

if.end:                                           ; preds = %repeat.end, %repeat.body
  %var.load21 = load i32, ptr @x.3, align 4
  %var.load22 = load i32, ptr @j.2, align 4
  %add23 = add i32 %var.load22, 1
  %array.gep24 = getelementptr [10 x i32], ptr @vet.5, i32 0, i32 %add23
  store i32 %var.load21, ptr %array.gep24, align 4
  %var.load25 = load i32, ptr @i.1, align 4
  %add26 = add i32 %var.load25, 1
  store i32 %add26, ptr @i.1, align 4
  br label %repeat.condition27

repeat.body8:                                     ; preds = %repeat.condition, %if.then
  %var.load9 = load i32, ptr @j.2, align 4
  %array.gep10 = getelementptr [10 x i32], ptr @vet.5, i32 0, i32 %var.load9
  %var.load11 = load i32, ptr %array.gep10, align 4
  %var.load12 = load i32, ptr @j.2, align 4
  %add = add i32 %var.load12, 1
  %array.gep13 = getelementptr [10 x i32], ptr @vet.5, i32 0, i32 %add
  store i32 %var.load11, ptr %array.gep13, align 4
  %var.load14 = load i32, ptr @j.2, align 4
  %sub15 = sub i32 %var.load14, 1
  store i32 %sub15, ptr @j.2, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body8
  %var.load16 = load i32, ptr @x.3, align 4
  %var.load17 = load i32, ptr @j.2, align 4
  %array.gep18 = getelementptr [10 x i32], ptr @vet.5, i32 0, i32 %var.load17
  %var.load19 = load i32, ptr %array.gep18, align 4
  %icmp20 = icmp slt i32 %var.load16, %var.load19
  br i1 %icmp20, label %repeat.end, label %repeat.body8

repeat.end:                                       ; preds = %repeat.condition
  br label %if.end

repeat.condition27:                               ; preds = %if.end
  %var.load29 = load i32, ptr @i.1, align 4
  %var.load30 = load i32, ptr @tam.4, align 4
  %icmp31 = icmp sle i32 %var.load29, %var.load30
  br i1 %icmp31, label %repeat.end28, label %repeat.body

repeat.end28:                                     ; preds = %repeat.condition27
  ret void
}

define void @printArray.7() {
entry:
  %p.8 = alloca i32, align 4
  store i32 0, ptr %p.8, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %p.8, align 4
  %array.gep = getelementptr [10 x i32], ptr @vet.5, i32 0, i32 %var.load
  %var.load1 = load i32, ptr %array.gep, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load1)
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load2 = load i32, ptr %p.8, align 4
  %var.load3 = load i32, ptr @tam.4, align 4
  %icmp = icmp slt i32 %var.load2, %var.load3
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  ret void
}

define i32 @main() {
entry:
  %z.10 = alloca i32, align 4
  store i32 0, ptr %z.10, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %z.10, align 4
  %var.load1 = load i32, ptr %z.10, align 4
  %array.gep = getelementptr [10 x i32], ptr @vet.5, i32 0, i32 %var.load1
  store i32 %var.load, ptr %array.gep, align 4
  %var.load2 = load i32, ptr %z.10, align 4
  %add = add i32 %var.load2, 1
  store i32 %add, ptr %z.10, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load3 = load i32, ptr %z.10, align 4
  %var.load4 = load i32, ptr @tam.4, align 4
  %icmp = icmp slt i32 %var.load3, %var.load4
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  call void @insert_sort.6()
  call void @printArray.7()
  ret i32 0
}

declare i32 @printf(ptr, ...)
