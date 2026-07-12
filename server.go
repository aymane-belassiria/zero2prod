package main

import(
	"fmt"
	"net/http"
	"net"
)

func handleHello(w http.ResponseWriter, r *http.Request){
	fmt.Fprint(w, "Hello, World!")
}
func main(){
	mux := http.NewServeMux()
	mux.HandleFunc("/", handleHello)

	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		fmt.Errorf("failed to bind random port")
	}
	defer listener.Close()

	port := listener.Addr().(*net.TCPAddr).Port
	fmt.Printf("Server is listening on port %d\n", port)
	if err = http.Serve(listener, mux); err != nil {
		fmt.Errorf("failed to start server: %s", err)
	}
}