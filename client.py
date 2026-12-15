import socket

s = socket.create_connection(("127.0.0.1", 8080))
while True:
    msg = input("> ")
    if not msg:
        break
    s.sendall(msg.encode("utf-8"))
    print("echo:", s.recv(1024).decode("utf-8"))
s.close()
