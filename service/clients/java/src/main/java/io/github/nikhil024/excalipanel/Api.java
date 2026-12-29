// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel;

import com.fasterxml.jackson.databind.JsonNode;
import io.github.nikhil024.excalipanel.model.*;
import java.util.List;
import java.util.Map;

/** Everything that can be asked for, in groups. Each answer has the revision of the landscape, if it's about one. */
public abstract class Api {
    abstract <T> Answer<T> one(Operation o, String[] places, Thing query, Object body, Options options, Class<T> gives);

    abstract <T> Iterable<T> all(Operation o, String[] places, Thing query, Options options, Class<T> item);

    record Operation(String method, String path, String body) {}

    public final DomainsApi domains = new DomainsApi();
    public final ObjectsApi objects = new ObjectsApi();

    public final class DomainsApi {

        /** Adds a domain. Needs a key that can write. */
        public Answer<Domain> create(String landscape, NewDomain body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/domains", "application/json"), new String[] {landscape}, null, body, Options.NONE, Domain.class);
        }

        /** Adds a domain. Needs a key that can write. */
        public Answer<Domain> create(String landscape, NewDomain body, DomainsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/domains", "application/json"), new String[] {landscape}, query, body, Options.NONE, Domain.class);
        }

        /** Adds a domain. Needs a key that can write. */
        public Answer<Domain> create(String landscape, NewDomain body, DomainsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/domains", "application/json"), new String[] {landscape}, query, body, options, Domain.class);
        }

        /** Deletes a domain with all that's in it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String domain) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, null, null, Options.NONE, Void.class);
        }

        /** Deletes a domain with all that's in it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String domain, DomainsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, query, null, Options.NONE, Void.class);
        }

        /** Deletes a domain with all that's in it. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String domain, DomainsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, query, null, options, Void.class);
        }

        /** Whether there's a domain. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String domain) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}/exists", null), new String[] {landscape, domain}, null, null, Options.NONE, Exists.class);
        }

        /** Whether there's a domain. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String domain, DomainsExistsQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}/exists", null), new String[] {landscape, domain}, query, null, Options.NONE, Exists.class);
        }

        /** Whether there's a domain. Needs a key that can read. */
        public Answer<Exists> exists(String landscape, String domain, DomainsExistsQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}/exists", null), new String[] {landscape, domain}, query, null, options, Exists.class);
        }

        /** Gives a domain. Needs a key that can read. */
        public Answer<Domain> get(String landscape, String domain) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, null, null, Options.NONE, Domain.class);
        }

        /** Gives a domain. Needs a key that can read. */
        public Answer<Domain> get(String landscape, String domain, DomainsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, query, null, Options.NONE, Domain.class);
        }

        /** Gives a domain. Needs a key that can read. */
        public Answer<Domain> get(String landscape, String domain, DomainsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains/{domain}", null), new String[] {landscape, domain}, query, null, options, Domain.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Answer<DomainPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, null, null, Options.NONE, DomainPage.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Answer<DomainPage> list(String landscape, DomainsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, query, null, Options.NONE, DomainPage.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Answer<DomainPage> list(String landscape, DomainsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, query, null, options, DomainPage.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Iterable<Domain> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, null, Options.NONE, Domain.class);
        }

        /** Lists the domains by name. Needs a key that can read. */
        public Iterable<Domain> all(String landscape, DomainsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/domains", null), new String[] {landscape}, query, Options.NONE, Domain.class);
        }

        /** Changes some fields of a domain. Needs a key that can write. */
        public Answer<Domain> update(String landscape, String domain, DomainFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/domains/{domain}", "application/json"), new String[] {landscape, domain}, null, body, Options.NONE, Domain.class);
        }

        /** Changes some fields of a domain. Needs a key that can write. */
        public Answer<Domain> update(String landscape, String domain, DomainFields body, DomainsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/domains/{domain}", "application/json"), new String[] {landscape, domain}, query, body, Options.NONE, Domain.class);
        }

        /** Changes some fields of a domain. Needs a key that can write. */
        public Answer<Domain> update(String landscape, String domain, DomainFields body, DomainsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/domains/{domain}", "application/json"), new String[] {landscape, domain}, query, body, options, Domain.class);
        }
    }

    public final class ObjectsApi {

        /** Adds an object to the model. Needs a key that can write. */
        public Answer<ModelObject> create(String landscape, NewObject body) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/objects", "application/json"), new String[] {landscape}, null, body, Options.NONE, ModelObject.class);
        }

        /** Adds an object to the model. Needs a key that can write. */
        public Answer<ModelObject> create(String landscape, NewObject body, ObjectsCreateQuery query) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/objects", "application/json"), new String[] {landscape}, query, body, Options.NONE, ModelObject.class);
        }

        /** Adds an object to the model. Needs a key that can write. */
        public Answer<ModelObject> create(String landscape, NewObject body, ObjectsCreateQuery query, Options options) {
            return Api.this.one(new Operation("POST", "/landscapes/{landscape}/objects", "application/json"), new String[] {landscape}, query, body, options, ModelObject.class);
        }

        /** Deletes an object with all that's in it, and its connections. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String object) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, null, null, Options.NONE, Void.class);
        }

        /** Deletes an object with all that's in it, and its connections. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String object, ObjectsDeleteQuery query) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, query, null, Options.NONE, Void.class);
        }

        /** Deletes an object with all that's in it, and its connections. Needs a key that can write. */
        public Answer<Void> delete(String landscape, String object, ObjectsDeleteQuery query, Options options) {
            return Api.this.one(new Operation("DELETE", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, query, null, options, Void.class);
        }

        /** Gives an object. Needs a key that can read. */
        public Answer<ModelObject> get(String landscape, String object) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, null, null, Options.NONE, ModelObject.class);
        }

        /** Gives an object. Needs a key that can read. */
        public Answer<ModelObject> get(String landscape, String object, ObjectsGetQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, query, null, Options.NONE, ModelObject.class);
        }

        /** Gives an object. Needs a key that can read. */
        public Answer<ModelObject> get(String landscape, String object, ObjectsGetQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects/{object}", null), new String[] {landscape, object}, query, null, options, ModelObject.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Answer<ObjectPage> list(String landscape) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, null, null, Options.NONE, ObjectPage.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Answer<ObjectPage> list(String landscape, ObjectsListQuery query) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, query, null, Options.NONE, ObjectPage.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Answer<ObjectPage> list(String landscape, ObjectsListQuery query, Options options) {
            return Api.this.one(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, query, null, options, ObjectPage.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Iterable<ModelObject> all(String landscape) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, null, Options.NONE, ModelObject.class);
        }

        /** Lists objects by name. Needs a key that can read. */
        public Iterable<ModelObject> all(String landscape, ObjectsListQuery query) {
            return Api.this.all(new Operation("GET", "/landscapes/{landscape}/objects", null), new String[] {landscape}, query, Options.NONE, ModelObject.class);
        }

        /** Changes some fields of an object, or moves it. Needs a key that can write. */
        public Answer<ModelObject> update(String landscape, String object, ObjectFields body) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/objects/{object}", "application/json"), new String[] {landscape, object}, null, body, Options.NONE, ModelObject.class);
        }

        /** Changes some fields of an object, or moves it. Needs a key that can write. */
        public Answer<ModelObject> update(String landscape, String object, ObjectFields body, ObjectsUpdateQuery query) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/objects/{object}", "application/json"), new String[] {landscape, object}, query, body, Options.NONE, ModelObject.class);
        }

        /** Changes some fields of an object, or moves it. Needs a key that can write. */
        public Answer<ModelObject> update(String landscape, String object, ObjectFields body, ObjectsUpdateQuery query, Options options) {
            return Api.this.one(new Operation("PATCH", "/landscapes/{landscape}/objects/{object}", "application/json"), new String[] {landscape, object}, query, body, options, ModelObject.class);
        }
    }
}
