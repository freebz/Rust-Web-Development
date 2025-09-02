# 코드 3-20 허용되지 않은 헤더에 대한 적설한 서버 측 응답

curl -X OPTIONS http://localhost:3030/questions \
  -H "Access-Control-Request-Method: PUT" \
  -H "Access-Control-Request-Headers: content-type" \
  -H "Origin: https://not-origin.io"

# CORS request forbidden: header not allowed