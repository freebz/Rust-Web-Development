// 코드 1-10 Go로 HTTP 서버를 만드는 간단한 예

package main

import (
		"fmt"
		"net/http"
)

func hello(w http.ResponseWriter, req *http.Request) {
		fmt.Fprintf(w, "hello\n")
}

func main() {
		http.HandleFunc("/hello", hello)
		http.ListenAndServe(":8090", nil)
}