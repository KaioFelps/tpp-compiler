; ModuleID = 'codegen-test-026.tpp'
source_filename = "codegen-test-026.tpp"

@fmt = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1
@fmt.1 = private unnamed_addr constant [3 x i8] c"%d\00", align 1

define void @paraBinario.1(i32 %0) {
entry:
  %j.5 = alloca i32, align 4
  %i.4 = alloca i32, align 4
  %N.3 = alloca [32 x i32], align 4
  %n.addr = alloca i32, align 4
  store i32 %0, ptr %n.addr, align 4
  store i32 0, ptr %i.4, align 4
  br label %repeat.body

repeat.body:                                      ; preds = %repeat.condition, %entry
  %var.load = load i32, ptr %n.addr, align 4
  %var.load1 = load i32, ptr %n.addr, align 4
  %sdiv = sdiv i32 %var.load1, 2
  %mul = mul i32 %sdiv, 2
  %sub = sub i32 %var.load, %mul
  %var.load2 = load i32, ptr %i.4, align 4
  %array.gep = getelementptr [32 x i32], ptr %N.3, i32 0, i32 %var.load2
  store i32 %sub, ptr %array.gep, align 4
  %var.load3 = load i32, ptr %n.addr, align 4
  %sdiv4 = sdiv i32 %var.load3, 2
  store i32 %sdiv4, ptr %n.addr, align 4
  %var.load5 = load i32, ptr %i.4, align 4
  %add = add i32 %var.load5, 1
  store i32 %add, ptr %i.4, align 4
  br label %repeat.condition

repeat.condition:                                 ; preds = %repeat.body
  %var.load6 = load i32, ptr %n.addr, align 4
  %icmp = icmp eq i32 %var.load6, 0
  br i1 %icmp, label %repeat.end, label %repeat.body

repeat.end:                                       ; preds = %repeat.condition
  %var.load7 = load i32, ptr %i.4, align 4
  %sub8 = sub i32 %var.load7, 1
  store i32 %sub8, ptr %j.5, align 4
  br label %repeat.body9

repeat.body9:                                     ; preds = %repeat.condition15, %repeat.end
  %var.load10 = load i32, ptr %j.5, align 4
  %array.gep11 = getelementptr [32 x i32], ptr %N.3, i32 0, i32 %var.load10
  %var.load12 = load i32, ptr %array.gep11, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load12)
  %var.load13 = load i32, ptr %j.5, align 4
  %sub14 = sub i32 %var.load13, 1
  store i32 %sub14, ptr %j.5, align 4
  br label %repeat.condition15

repeat.condition15:                               ; preds = %repeat.body9
  %var.load17 = load i32, ptr %j.5, align 4
  %icmp18 = icmp slt i32 %var.load17, 0
  br i1 %icmp18, label %repeat.end16, label %repeat.body9

repeat.end16:                                     ; preds = %repeat.condition15
  ret void
}

define i32 @main() {
entry:
  %num.7 = alloca i32, align 4
  %scanf = call i32 (ptr, ...) @scanf(ptr @fmt.1, ptr %num.7)
  %var.load = load i32, ptr %num.7, align 4
  call void @paraBinario.1(i32 %var.load)
  ret i32 0
}

declare i32 @printf(ptr, ...)

declare i32 @scanf(ptr, ...)
