x=$(curl --header "Content-Type: plain/text" --request POST --data '{"numbers": [5, 5, 5, 5]}' http://localhost:8199)

if [ "$x" = "5" ]; then
    echo "Server works"
    exit 1
    else
    echo "Incorrect response from server"
    exit 0
fi
