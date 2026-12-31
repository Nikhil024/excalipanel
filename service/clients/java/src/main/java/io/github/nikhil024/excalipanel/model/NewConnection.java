// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewConnection extends Thing {
    public String description() {
        return read("description", String.class);
    }

    public NewConnection description(String value) {
        put("description", value);
        return this;
    }

    public Direction direction() {
        return read("direction", Direction.class);
    }

    public NewConnection direction(Direction value) {
        put("direction", value);
        return this;
    }

    public String externalId() {
        return read("externalId", String.class);
    }

    public NewConnection externalId(String value) {
        put("externalId", value);
        return this;
    }

    public String from() {
        return read("from", String.class);
    }

    public NewConnection from(String value) {
        put("from", value);
        return this;
    }

    public List<String> handles() {
        return readList("handles", String.class);
    }

    public NewConnection handles(List<String> value) {
        put("handles", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public NewConnection id(String value) {
        put("id", value);
        return this;
    }

    public Map<String, String> labels() {
        return readMap("labels", String.class);
    }

    public NewConnection labels(Map<String, String> value) {
        put("labels", value);
        return this;
    }

    public List<Link> links() {
        return readList("links", Link.class);
    }

    public NewConnection links(List<Link> value) {
        put("links", value);
        return this;
    }

    /** What's written on it. Can be empty. */
    public String name() {
        return read("name", String.class);
    }

    public NewConnection name(String value) {
        put("name", value);
        return this;
    }

    /** What kind of a connection it is, if that's to be said. */
    public Relation relation() {
        return read("relation", Relation.class);
    }

    public NewConnection relation(Relation value) {
        put("relation", value);
        return this;
    }

    public Status status() {
        return read("status", Status.class);
    }

    public NewConnection status(Status value) {
        put("status", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public NewConnection tags(List<String> value) {
        put("tags", value);
        return this;
    }

    public List<String> technologies() {
        return readList("technologies", String.class);
    }

    public NewConnection technologies(List<String> value) {
        put("technologies", value);
        return this;
    }

    public String to() {
        return read("to", String.class);
    }

    public NewConnection to(String value) {
        put("to", value);
        return this;
    }

    /** What it goes through, such as a queue. */
    public String via() {
        return read("via", String.class);
    }

    public NewConnection via(String value) {
        put("via", value);
        return this;
    }
}
