; ModuleID = 'codegen-test-025.tpp'
source_filename = "codegen-test-025.tpp"

@fmt = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define i32 @maiorvetor.1(ptr %0, i32 %1) {
entry:
  %i.5 = alloca i32, align 4
  %maior.4 = alloca i32, align 4
  %tam.addr = alloca i32, align 4
  store i32 %1, ptr %tam.addr, align 4
  store i32 0, ptr %i.5, align 4
  %array.param.gep = getelementptr i32, ptr %0, i32 0
  %var.load = load i32, ptr %array.param.gep, align 4
  store i32 %var.load, ptr %maior.4, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load1 = load i32, ptr %i.5, align 4
  %array.param.gep2 = getelementptr i32, ptr %0, i32 %var.load1
  %var.load3 = load i32, ptr %array.param.gep2, align 4
  %var.load4 = load i32, ptr %maior.4, align 4
  %icmp = icmp sgt i32 %var.load3, %var.load4
  br i1 %icmp, label %if.then, label %if.end

if.then:                                          ; preds = %repeat.body
  %var.load5 = load i32, ptr %i.5, align 4
  %array.param.gep6 = getelementptr i32, ptr %0, i32 %var.load5
  %var.load7 = load i32, ptr %array.param.gep6, align 4
  store i32 %var.load7, ptr %maior.4, align 4
  br label %if.end

if.end:                                           ; preds = %if.then, %repeat.body
  %var.load8 = load i32, ptr %i.5, align 4
  %add = add i32 %var.load8, 1
  store i32 %add, ptr %i.5, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %if.end
  %var.load9 = load i32, ptr %i.5, align 4
  %var.load10 = load i32, ptr %tam.addr, align 4
  %icmp11 = icmp eq i32 %var.load9, %var.load10
  br i1 %icmp11, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  %var.load12 = load i32, ptr %maior.4, align 4
  ret i32 %var.load12
}

define i32 @main() {
entry:
  %maior.8 = alloca i32, align 4
  %v.7 = alloca [5 x i32], align 4
  store [5 x i32] zeroinitializer, ptr %v.7, align 4
  %array.init.gep = getelementptr [5 x i32], ptr %v.7, i32 0, i32 0
  store i32 1, ptr %array.init.gep, align 4
  %array.init.gep1 = getelementptr [5 x i32], ptr %v.7, i32 0, i32 1
  store i32 2, ptr %array.init.gep1, align 4
  %array.init.gep2 = getelementptr [5 x i32], ptr %v.7, i32 0, i32 2
  store i32 3, ptr %array.init.gep2, align 4
  %array.init.gep3 = getelementptr [5 x i32], ptr %v.7, i32 0, i32 3
  store i32 4, ptr %array.init.gep3, align 4
  %array.init.gep4 = getelementptr [5 x i32], ptr %v.7, i32 0, i32 4
  store i32 5, ptr %array.init.gep4, align 4
  %call = call i32 @maiorvetor.1(ptr %v.7, i32 5)
  store i32 %call, ptr %maior.8, align 4
  %var.load = load i32, ptr %maior.8, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load)
  ret i32 0
}

declare i32 @printf(ptr, ...)
