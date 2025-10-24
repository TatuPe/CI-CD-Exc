package com.exercise;

import com.sun.net.httpserver.HttpServer;
import com.sun.net.httpserver.Headers;

import org.json.*;

import java.io.BufferedReader;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.net.InetSocketAddress;
import java.nio.charset.StandardCharsets;

public class Main {
    public static void main(String[] args) throws IOException {
        HttpServer server = HttpServer.create(new InetSocketAddress(8199), 0);


        server.createContext("/", exchange -> {
            byte[] body;

            Headers responseHeaders = exchange.getResponseHeaders();
            responseHeaders.add("Content-Type", "text/plain; charset=UTF-8");

            String request = exchange.getRequestMethod();
            if (request.equals("POST")) {
                String rString = readRequestBody(exchange.getRequestBody());

                int avg = countNumbers(rString);
                System.out.println("Average of numbers: " + avg);

                String payload = String.format("%d", avg);
                body = payload.getBytes(StandardCharsets.UTF_8);
                exchange.sendResponseHeaders(200, body.length);
            }
            else {
                String payload = "Only POST Requests Here!";
                body = payload.getBytes(StandardCharsets.UTF_8);
                exchange.sendResponseHeaders(400, body.length);
            }

            OutputStream responseBodyStream = exchange.getResponseBody();
            responseBodyStream.write(body);
            responseBodyStream.flush();
            responseBodyStream.close();
        });

        System.out.println("Server started!");
        server.start();
    }

    private static String readRequestBody(InputStream is) {

        try {
            InputStreamReader isr = new InputStreamReader(is);
            BufferedReader br = new BufferedReader(isr);
            StringBuffer sb = new StringBuffer();

            String str;
            while ((str = br.readLine()) != null) {
                sb.append(str);
                
            }

            return sb.toString();
        }
        catch (IOException e) {
            System.out.println(e);
            return "";
        } 
    }

    private static int countNumbers(String jsonString) {

        try {
            JSONObject jo = new JSONObject(jsonString);
            JSONArray jArray = jo.getJSONArray("numbers");
            
            int average = 0;
            for (int i = 0; i < jArray.length(); i++) {
                average += jArray.getInt(i);
            }
            average = average / jArray.length();
            
            return average;
        }
        catch (JSONException e) {
            System.out.println(e);
            return 0;
        }
    }
}

