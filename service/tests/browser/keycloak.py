# Makes a realm in a Keycloak on this computer, with people, groups, and this server as a SAML client: keycloak.py <entity> <answers>. See keycloak.cjs
import json,sys,urllib.request,urllib.parse
B='http://localhost:8181'; entity,acs=sys.argv[1:3]
op=urllib.request.build_opener(urllib.request.ProxyHandler({}))
def call(m,p,b=None,form=False,tok=None):
    d=None if b is None else (urllib.parse.urlencode(b) if form else json.dumps(b)).encode()
    r=urllib.request.Request(B+p,data=d,method=m,headers={'content-type':'application/x-www-form-urlencoded' if form else 'application/json',**({'authorization':'Bearer '+tok} if tok else {})})
    try: a=op.open(r); t=a.read().decode(); return a.status,(json.loads(t) if t.startswith(('{','[')) else t)
    except urllib.error.HTTPError as e: return e.code,e.read().decode()
tok=call('POST','/realms/master/protocol/openid-connect/token',{'grant_type':'password','client_id':'admin-cli','username':'admin','password':'admin'},True)[1]['access_token']
c=lambda m,p,b=None: call(m,'/admin/realms'+p,b,tok=tok)
c('DELETE','/acme'); print(c('POST','',{'realm':'acme','enabled':True,'displayName':'Acme','sslRequired':'none'}))
for g in ('architects','everybody'): c('POST','/acme/groups',{'name':g})
for n,l,e,g in (('Ann','Archer','ann@example.com',['architects']),('Ben','Baker','ben@example.com',['everybody']),('Finn','Fisher','finn@example.com',['architects']),('Pat','Partner','pat@partner.example',[]),('Mal','Lory','mal@evil.example',[])):
    print(n,c('POST','/acme/users',{'username':n.lower(),'enabled':True,'firstName':n,'lastName':l,'email':e,'emailVerified':True,'groups':g,'credentials':[{'type':'password','value':'pw','temporary':False}]})[0])
m=lambda name,kind,cfg: {'name':name,'protocol':'saml','protocolMapper':kind,'config':cfg}
print(c('POST','/acme/clients',{'clientId':entity,'protocol':'saml','enabled':True,'redirectUris':[acs],'adminUrl':acs,'fullScopeAllowed':False,
 'attributes':{'saml.assertion.signature':'true','saml.server.signature':'true','saml.client.signature':'false','saml.force.post.binding':'true','saml_name_id_format':'persistent','saml.signature.algorithm':'RSA_SHA256','saml_assertion_consumer_url_post':acs},
 'protocolMappers':[m('email','saml-user-property-mapper',{'user.attribute':'email','friendly.name':'email','attribute.name':'email','attribute.nameformat':'Basic'}),m('first','saml-user-property-mapper',{'user.attribute':'firstName','attribute.name':'firstName','attribute.nameformat':'Basic'}),m('last','saml-user-property-mapper',{'user.attribute':'lastName','attribute.name':'lastName','attribute.nameformat':'Basic'}),m('groups','saml-group-membership-mapper',{'attribute.name':'groups','attribute.nameformat':'Basic','single':'true','full.path':'false'})]}))
