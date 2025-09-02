# 코드 3-14 OPTIONS 요청을 curl을 통해 보내기

curl -X OPTIONS http://localhost:3030/questions \
  -H "Access-Control-Request-Method: PUT" \
  -H "Access-Control-Request-Headers: content-type" \
  -H "Origin: https://not-origin.io" -verbose