FROM alpine/java:21-jre

COPY ./app/target/app-1.0-jar-with-dependencies.jar ./app.jar

EXPOSE 8199

CMD ["java", "-jar", "app.jar"]
