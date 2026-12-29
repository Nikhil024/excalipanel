// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** An event that was sent, or is about to be. */
public final class Delivery extends Thing {
    /** The same however often it's sent. It's in the header `webhook-id`. */
    public String id() {
        return read("id", String.class);
    }

    public Delivery id(String value) {
        put("id", value);
        return this;
    }

    public String landscape() {
        return read("landscape", String.class);
    }

    public Delivery landscape(String value) {
        put("landscape", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Delivery name(String value) {
        put("name", value);
        return this;
    }

    /** When it's tried next. */
    public Long next() {
        return read("next", Long.class);
    }

    public Delivery next(Long value) {
        put("next", value);
        return this;
    }

    /** Of the record that it's about. */
    public String record_() {
        return read("record", String.class);
    }

    public Delivery record_(String value) {
        put("record", value);
        return this;
    }

    public Long revision() {
        return read("revision", Long.class);
    }

    public Delivery revision(Long value) {
        put("revision", value);
        return this;
    }

    /** `waiting`, `delivered`, `failed`, or `stopped` as the webhook was turned off before. */
    public String state() {
        return read("state", String.class);
    }

    public Delivery state(String value) {
        put("state", value);
        return this;
    }

    /** What was answered the last time. What else was in the answer isn't looked at. */
    public Long status() {
        return read("status", Long.class);
    }

    public Delivery status(Long value) {
        put("status", value);
        return this;
    }

    public Long time() {
        return read("time", Long.class);
    }

    public Delivery time(Long value) {
        put("time", value);
        return this;
    }

    /** When it was tried last. */
    public Long tried() {
        return read("tried", Long.class);
    }

    public Delivery tried(Long value) {
        put("tried", value);
        return this;
    }

    public Long tries() {
        return read("tries", Long.class);
    }

    public Delivery tries(Long value) {
        put("tries", value);
        return this;
    }

    public String type() {
        return read("type", String.class);
    }

    public Delivery type(String value) {
        put("type", value);
        return this;
    }

    public String webhook() {
        return read("webhook", String.class);
    }

    public Delivery webhook(String value) {
        put("webhook", value);
        return this;
    }

    /** Why it didn't work the last time: `answered`, `no-address`, `no-connection` or `too-slow`. */
    public String why() {
        return read("why", String.class);
    }

    public Delivery why(String value) {
        put("why", value);
        return this;
    }
}
