# 코드 8-11 curl 요청 결과가 이제 내부 서버 에러를 제대로 반환한다

curl --location --request POST 'localhost:3030/questions' \
  --header 'Content-Type: application/json' \
  --data-raw '{
      "title": "NEW ass TITLE",
      "content": "OLD CONTENT shit"
  }'
# Internal Server Error