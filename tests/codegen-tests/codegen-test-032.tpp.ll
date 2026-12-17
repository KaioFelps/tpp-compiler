; ModuleID = 'codegen-test-032.tpp'
source_filename = "codegen-test-032.tpp"

@fmt = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @partition.1(ptr %0, i32 %1, i32 %2) {
entry:
  %aux.8 = alloca i32, align 4
  %j.7 = alloca i32, align 4
  %i.6 = alloca i32, align 4
  %pivo.5 = alloca i32, align 4
  %e.addr = alloca i32, align 4
  store i32 %1, ptr %e.addr, align 4
  %d.addr = alloca i32, align 4
  store i32 %2, ptr %d.addr, align 4
  %var.load = load i32, ptr %e.addr, align 4
  %array.param.gep = getelementptr i32, ptr %0, i32 %var.load
  %var.load1 = load i32, ptr %array.param.gep, align 4
  store i32 %var.load1, ptr %pivo.5, align 4
  %var.load2 = load i32, ptr %e.addr, align 4
  %sub = sub i32 %var.load2, 1
  store i32 %sub, ptr %i.6, align 4
  %var.load3 = load i32, ptr %d.addr, align 4
  %add = add i32 %var.load3, 1
  store i32 %add, ptr %j.7, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition36, %entry
  br label %repeat.body4

repeat.body4:                                     ; preds = %repeat.condition, %repeat.body
  %var.load5 = load i32, ptr %i.6, align 4
  %add6 = add i32 %var.load5, 1
  store i32 %add6, ptr %i.6, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body4
  %var.load7 = load i32, ptr %i.6, align 4
  %array.param.gep8 = getelementptr i32, ptr %0, i32 %var.load7
  %var.load9 = load i32, ptr %array.param.gep8, align 4
  %var.load10 = load i32, ptr %pivo.5, align 4
  %icmp = icmp eq i32 %var.load9, %var.load10
  br i1 %icmp, label %repeat.end, label %repeat.body4

repeat.end:                                       ; preds = %repeat.condition
  br label %repeat.body11

repeat.body11:                                    ; preds = %repeat.condition14, %repeat.end
  %var.load12 = load i32, ptr %j.7, align 4
  %add13 = add i32 %var.load12, 1
  store i32 %add13, ptr %j.7, align 4
  br label %repeat.condition14

repeat.condition14:                               ; preds = %repeat.body11
  %var.load16 = load i32, ptr %j.7, align 4
  %array.param.gep17 = getelementptr i32, ptr %0, i32 %var.load16
  %var.load18 = load i32, ptr %array.param.gep17, align 4
  %var.load19 = load i32, ptr %pivo.5, align 4
  %icmp20 = icmp eq i32 %var.load18, %var.load19
  br i1 %icmp20, label %repeat.end15, label %repeat.body11

repeat.end15:                                     ; preds = %repeat.condition14
  %var.load21 = load i32, ptr %i.6, align 4
  %var.load22 = load i32, ptr %j.7, align 4
  %icmp23 = icmp sge i32 %var.load21, %var.load22
  br i1 %icmp23, label %if.then, label %if.end

if.then:                                          ; preds = %repeat.end15
  %var.load24 = load i32, ptr %j.7, align 4
  ret i32 %var.load24

if.end:                                           ; preds = %repeat.end15
  %var.load25 = load i32, ptr %i.6, align 4
  %array.param.gep26 = getelementptr i32, ptr %0, i32 %var.load25
  %var.load27 = load i32, ptr %array.param.gep26, align 4
  store i32 %var.load27, ptr %aux.8, align 4
  %var.load28 = load i32, ptr %j.7, align 4
  %array.param.gep29 = getelementptr i32, ptr %0, i32 %var.load28
  %var.load30 = load i32, ptr %array.param.gep29, align 4
  %var.load31 = load i32, ptr %i.6, align 4
  %array.param.gep32 = getelementptr i32, ptr %0, i32 %var.load31
  store i32 %var.load30, ptr %array.param.gep32, align 4
  %var.load33 = load i32, ptr %aux.8, align 4
  %var.load34 = load i32, ptr %j.7, align 4
  %array.param.gep35 = getelementptr i32, ptr %0, i32 %var.load34
  store i32 %var.load33, ptr %array.param.gep35, align 4
  br label %repeat.condition36

repeat.condition36:                               ; preds = %if.end
  br i1 false, label %repeat.end37, label %repeat.body

repeat.end37:                                     ; preds = %repeat.condition36
  unreachable
}

define void @quick.9(ptr %0, i32 %1, i32 %2) {
entry:
  %p.13 = alloca i32, align 4
  %e.addr = alloca i32, align 4
  store i32 %1, ptr %e.addr, align 4
  %d.addr = alloca i32, align 4
  store i32 %2, ptr %d.addr, align 4
  %var.load = load i32, ptr %e.addr, align 4
  %var.load1 = load i32, ptr %d.addr, align 4
  %icmp = icmp slt i32 %var.load, %var.load1
  br i1 %icmp, label %if.then, label %if.end

if.then:                                          ; preds = %entry
  %var.load2 = load i32, ptr %e.addr, align 4
  %var.load3 = load i32, ptr %d.addr, align 4
  %call = call i32 @partition.1(ptr %0, i32 %var.load2, i32 %var.load3)
  store i32 %call, ptr %p.13, align 4
  %var.load4 = load i32, ptr %e.addr, align 4
  %var.load5 = load i32, ptr %p.13, align 4
  call void @quick.9(ptr %0, i32 %var.load4, i32 %var.load5)
  %var.load6 = load i32, ptr %p.13, align 4
  %add = add i32 %var.load6, 1
  %var.load7 = load i32, ptr %d.addr, align 4
  call void @quick.9(ptr %0, i32 %add, i32 %var.load7)
  br label %if.end

if.end:                                           ; preds = %if.then, %entry
  ret void
}

define i32 @main() {
entry:
  %v.16 = alloca [10 x i32], align 4
  %i.15 = alloca i32, align 4
  %array.gep = getelementptr [10 x i32], ptr %v.16, i32 0, i32 0
  store i32 5, ptr %array.gep, align 4
  %array.gep1 = getelementptr [10 x i32], ptr %v.16, i32 0, i32 1
  store i32 3, ptr %array.gep1, align 4
  %array.gep2 = getelementptr [10 x i32], ptr %v.16, i32 0, i32 2
  store i32 2, ptr %array.gep2, align 4
  %array.gep3 = getelementptr [10 x i32], ptr %v.16, i32 0, i32 3
  store i32 4, ptr %array.gep3, align 4
  %array.gep4 = getelementptr [10 x i32], ptr %v.16, i32 0, i32 4
  store i32 7, ptr %array.gep4, align 4
  %array.gep5 = getelementptr [10 x i32], ptr %v.16, i32 0, i32 5
  store i32 1, ptr %array.gep5, align 4
  %array.gep6 = getelementptr [10 x i32], ptr %v.16, i32 0, i32 6
  store i32 0, ptr %array.gep6, align 4
  %array.gep7 = getelementptr [10 x i32], ptr %v.16, i32 0, i32 7
  store i32 6, ptr %array.gep7, align 4
  %array.gep8 = getelementptr [10 x i32], ptr %v.16, i32 0, i32 8
  store i32 9, ptr %array.gep8, align 4
  %array.gep9 = getelementptr [10 x i32], ptr %v.16, i32 0, i32 9
  store i32 8, ptr %array.gep9, align 4
  call void @quick.9(ptr %v.16, i32 0, i32 9)
  store i32 0, ptr %i.15, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %i.15, align 4
  %array.gep10 = getelementptr [10 x i32], ptr %v.16, i32 0, i32 %var.load
  %var.load11 = load i32, ptr %array.gep10, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load11)
  %var.load12 = load i32, ptr %i.15, align 4
  %add = add i32 %var.load12, 1
  store i32 %add, ptr %i.15, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load13 = load i32, ptr %i.15, align 4
  %icmp = icmp eq i32 %var.load13, 10
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  ret i32 0
}

declare i32 @printf(ptr, ...)
