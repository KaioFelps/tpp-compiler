; ModuleID = 'codegen-test-037.tpp'
source_filename = "codegen-test-037.tpp"

@fmt = private unnamed_addr constant [4 x i8] c"%d\0A\00", align 1

define { i32, float } @soma_e_media.1(i32 %0, i32 %1) {
entry:
  %m.5 = alloca float, align 4
  %s.4 = alloca i32, align 4
  %x.addr = alloca i32, align 4
  store i32 %0, ptr %x.addr, align 4
  %y.addr = alloca i32, align 4
  store i32 %1, ptr %y.addr, align 4
  %var.load = load i32, ptr %x.addr, align 4
  %var.load1 = load i32, ptr %y.addr, align 4
  %add = add i32 %var.load, %var.load1
  store i32 %add, ptr %s.4, align 4
  %var.load2 = load i32, ptr %s.4, align 4
  %sitofp = sitofp i32 %var.load2 to float
  %fdiv = fdiv float %sitofp, 2.000000e+00
  store float %fdiv, ptr %m.5, align 4
  %var.load3 = load i32, ptr %s.4, align 4
  %var.load4 = load float, ptr %m.5, align 4
  %return.insert = insertvalue { i32, float } zeroinitializer, i32 %var.load3, 0
  %return.insert5 = insertvalue { i32, float } %return.insert, float %var.load4, 1
  ret { i32, float } %return.insert5
}

define i32 @main() {
entry:
  %m.8 = alloca float, align 4
  %s.7 = alloca i32, align 4
  %call = call { i32, float } @soma_e_media.1(i32 10, i32 20)
  %ret.part = extractvalue { i32, float } %call, 0
  %ret.part1 = extractvalue { i32, float } %call, 1
  store i32 %ret.part, ptr %s.7, align 4
  store float %ret.part1, ptr %m.8, align 4
  %var.load = load i32, ptr %s.7, align 4
  %printf = call i32 (ptr, ...) @printf(ptr @fmt, i32 %var.load)
  %var.load2 = load float, ptr %m.8, align 4
  %fcmp = fcmp oeq float %var.load2, 1.500000e+01
  br i1 %fcmp, label %if.then, label %if.else

if.then:                                          ; preds = %entry
  %printf3 = call i32 (ptr, ...) @printf(ptr @fmt, i32 1)
  br label %if.end

if.else:                                          ; preds = %entry
  %printf4 = call i32 (ptr, ...) @printf(ptr @fmt, i32 0)
  br label %if.end

if.end:                                           ; preds = %if.else, %if.then
  ret i32 0
}

declare i32 @printf(ptr, ...)
