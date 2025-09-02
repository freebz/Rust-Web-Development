# 코드 3-18 서버에 요청을 하는 쪽에서 얻는 curl 에러 응답

curl -X OPTIONS http://localhost:3030/questions \
  -H "Access-Control-Request-Method: PUT" \
  -H "Access-Control-Request-Headers: content-type" \
  -H "Origin: https://not-origin.io" -verbose

# *   Trying 127.0.0.1:3030...
# * Connected to localhost (127.0.0.1) port 3030 (#0)
# > OPTIONS /questions HTTP/1.1
# > Host: localhost:3030
# > User-Agent: curl/8.7.1
# > Accept: */*
# > Referer: rbose
# > Access-Control-Request-Method: PUT
# > Access-Control-Request-Headers: content-type
# > Origin: https://not-origin.io
# > 
# * Request completely sent off
# < HTTP/1.1 404 Not Found
# < content-type: text/plain; charset=utf-8
# < content-length: 15
# < date: Mon, 01 Sep 2025 12:09:41 GMT
# < 
# * Connection #0 to host localhost left intact
# Route not found%     