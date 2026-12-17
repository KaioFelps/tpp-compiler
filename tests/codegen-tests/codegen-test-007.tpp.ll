; ModuleID = 'codegen-test-007.tpp'
source_filename = "codegen-test-007.tpp"

@a.1 = global i32 0

define i32 @main() {
entry:
  %ret.3 = alloca i32, align 4
  store i32 25, ptr @a.1, align 4
  %var.load = load i32, ptr @a.1, align 4
  %icmp = icmp sgt i32 %var.load, 5
  br i1 %icmp, label %if.then, label %if.else

if.then:                                          ; preds = %entry
  %var.load1 = load i32, ptr @a.1, align 4
  %icmp2 = icmp slt i32 %var.load1, 20
  br i1 %icmp2, label %if.then3, label %if.else4

if.else:                                          ; preds = %entry
  store i32 0, ptr %ret.3, align 4
  br label %if.end5

if.then3:                                         ; preds = %if.then
  store i32 1, ptr %ret.3, align 4
  br label %if.end

if.else4:                                         ; preds = %if.then
  store i32 2, ptr %ret.3, align 4
  br label %if.end

if.end:                                           ; preds = %if.else4, %if.then3
  br label %if.end5

if.end5:                                          ; preds = %if.else, %if.end
  %var.load6 = load i32, ptr %ret.3, align 4
  ret i32 %var.load6
}
