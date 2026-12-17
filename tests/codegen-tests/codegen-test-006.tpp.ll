; ModuleID = 'codegen-test-006.tpp'
source_filename = "codegen-test-006.tpp"

@a.1 = global i32 0

define i32 @main() {
entry:
  %ret.3 = alloca i32, align 4
  store i32 3, ptr @a.1, align 4
  %var.load = load i32, ptr @a.1, align 4
  %icmp = icmp sgt i32 %var.load, 5
  br i1 %icmp, label %if.then, label %if.else

if.then:                                          ; preds = %entry
  store i32 1, ptr %ret.3, align 4
  br label %if.end

if.else:                                          ; preds = %entry
  store i32 2, ptr %ret.3, align 4
  br label %if.end

if.end:                                           ; preds = %if.else, %if.then
  %var.load1 = load i32, ptr %ret.3, align 4
  ret i32 %var.load1
}
